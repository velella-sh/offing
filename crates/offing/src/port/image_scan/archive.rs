//! Port of `src/image-scan/archive.ts`.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::MultiGzDecoder;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::offing_error::{PortError, PortResult};

use super::inventory::{evidence_file, object};

pub const MAX_ARCHIVE_BYTES: u64 = 8 * 1024 * 1024 * 1024;
pub const MAX_METADATA_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_ENTRIES: u64 = 500_000;
const MAX_METADATA_ENTRY_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TAR_META_BYTES: u64 = 64 * 1024;

static RUNTIME_BINARIES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:usr/(?:local/)?bin/(?:node|python\d+(?:\.\d+)?)|usr/local/go/bin/go)$")
        .expect("runtime binary regex")
});

fn plain(message: impl Into<String>) -> PortError {
    PortError::plain(message)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// ```typescript
/// archivePath(value: unknown): string
/// ```
pub fn archive_path(value: &Value) -> PortResult<String> {
    let Some(text) = value.as_str() else {
        return Err(plain("Invalid image archive path."));
    };
    if utf16_len(text) > 1024
        || text.chars().any(|character| {
            character == '\\' || (character as u32) < 32 || (character as u32) == 127
        })
    {
        return Err(plain("Invalid image archive path."));
    }
    if text.starts_with('/') || text.split('/').any(|part| part == "..") {
        return Err(plain("Unsafe image archive path."));
    }
    Ok(posix_normalize(text).trim_end_matches('/').to_owned())
}

/// ```typescript
/// unsafePathCharacter(character: string): boolean
/// ```
pub fn unsafe_path_character(character: &str) -> bool {
    character.chars().next().is_some_and(|character| {
        character == '\\' || (character as u32) < 32 || (character as u32) == 127
    })
}

fn posix_normalize(value: &str) -> String {
    if value.is_empty() {
        return ".".into();
    }
    let absolute = value.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for segment in value.split('/') {
        match segment {
            "" | "." => {}
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".into()
    } else {
        joined
    }
}

fn posix_dirname(path: &str) -> String {
    if path.is_empty() {
        return ".".into();
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".into();
    }
    match trimmed.rfind('/') {
        Some(0) => "/".into(),
        Some(index) => trimmed[..index].to_owned(),
        None => ".".into(),
    }
}

fn posix_join(left: &str, right: &str) -> String {
    if left.is_empty() || left == "." {
        right.to_owned()
    } else if right.is_empty() || right == "." {
        left.to_owned()
    } else {
        format!("{left}/{right}")
    }
}

fn posix_basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    }
}

#[derive(Clone, Debug)]
pub struct TarEntry<'a> {
    pub path: String,
    pub type_flag: u8,
    pub size: u64,
    pub data: &'a [u8],
}

impl TarEntry<'_> {
    fn is_directory(&self) -> bool {
        self.type_flag == b'5'
    }

    fn is_regular(&self) -> bool {
        matches!(self.type_flag, b'0' | 0 | b'7')
    }
}

fn field_text(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn octal_or_binary(bytes: &[u8]) -> Option<u64> {
    if bytes.first().is_some_and(|byte| *byte & 0x80 != 0) {
        let mut value: u64 = (bytes[0] & 0x7f) as u64;
        for byte in &bytes[1..] {
            value = value.checked_mul(256)?.checked_add(*byte as u64)?;
        }
        return Some(value);
    }
    let text = String::from_utf8_lossy(bytes);
    let trimmed = text.trim_matches(|character: char| character == '\0' || character == ' ');
    if trimmed.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(trimmed, 8).ok()
}

fn pax_error() -> PortError {
    plain("Malformed PAX header in image archive.")
}

fn parse_pax(data: &[u8]) -> PortResult<HashMap<String, String>> {
    let mut values = HashMap::new();
    let mut at = 0usize;
    while at < data.len() {
        let Some(space) = data[at..].iter().position(|byte| *byte == b' ') else {
            return Err(pax_error());
        };
        let space = at + space;
        let length = std::str::from_utf8(&data[at..space])
            .map_err(|_| pax_error())?
            .parse::<usize>()
            .map_err(|_| pax_error())?;
        let record_end = at.checked_add(length).ok_or_else(pax_error)?;
        if space >= record_end || record_end > data.len() {
            return Err(pax_error());
        }
        let record = &data[space + 1..record_end];
        if record.last() != Some(&b'\n') {
            return Err(pax_error());
        }
        let record = &record[..record.len() - 1];
        let Some(equals) = record.iter().position(|byte| *byte == b'=') else {
            return Err(pax_error());
        };
        let key = std::str::from_utf8(&record[..equals]).map_err(|_| pax_error())?;
        let value = std::str::from_utf8(&record[equals + 1..]).map_err(|_| pax_error())?;
        values.insert(key.to_owned(), value.to_owned());
        at = record_end;
    }
    Ok(values)
}

fn decode_stream(data: &[u8]) -> PortResult<Cow<'_, [u8]>> {
    if data.starts_with(&[0x1f, 0x8b]) {
        let decoder = MultiGzDecoder::new(data);
        let mut limited = decoder.take(MAX_ARCHIVE_BYTES.saturating_add(1));
        let mut output = Vec::new();
        limited
            .read_to_end(&mut output)
            .map_err(|error| plain(error.to_string()))?;
        if output.len() as u64 > MAX_ARCHIVE_BYTES {
            return Err(plain("Image archive exceeds the entry or size limit."));
        }
        Ok(Cow::Owned(output))
    } else {
        Ok(Cow::Borrowed(data))
    }
}

fn parse_tar(data: &[u8]) -> PortResult<Vec<TarEntry<'_>>> {
    let mut entries = Vec::new();
    let mut at = 0usize;
    let mut next_path: Option<String> = None;
    let mut next_size: Option<u64> = None;
    while at + 512 <= data.len() {
        let header = &data[at..at + 512];
        if header.iter().all(|byte| *byte == 0) {
            break;
        }
        let mut name = field_text(&header[..100]);
        let prefix = field_text(&header[345..500]);
        if !prefix.is_empty() {
            name = format!("{prefix}/{name}");
        }
        let size = octal_or_binary(&header[124..136]).unwrap_or(0);
        let type_flag = header[156];
        let size_value = next_size.take().unwrap_or(size);
        let path_value = next_path.take().unwrap_or(name);
        if matches!(type_flag, b'L' | b'x' | b'g') && size_value > MAX_TAR_META_BYTES {
            return Err(plain("Image metadata exceeds the size limit."));
        }
        let data_start = at + 512;
        let size_usize = usize::try_from(size_value)
            .map_err(|_| plain("Image archive was truncated while reading."))?;
        let data_end = data_start
            .checked_add(size_usize)
            .ok_or_else(|| plain("Image archive was truncated while reading."))?;
        if data_end > data.len() {
            return Err(plain("Image archive was truncated while reading."));
        }
        let body = &data[data_start..data_end];
        at = data_start
            .checked_add(size_usize.div_ceil(512).saturating_mul(512))
            .ok_or_else(|| plain("Image archive was truncated while reading."))?;
        match type_flag {
            b'L' => {
                next_path = Some(field_text(body));
                continue;
            }
            b'x' | b'g' => {
                let fields = parse_pax(body)?;
                if let Some(path) = fields.get("path") {
                    next_path = Some(path.clone());
                }
                continue;
            }
            _ => {}
        }
        entries.push(TarEntry {
            path: path_value,
            type_flag,
            size: size_value,
            data: body,
        });
    }
    Ok(entries)
}

/// ```typescript
/// regular(entry: ReadEntry): boolean
/// ```
pub fn regular(entry: &TarEntry<'_>) -> bool {
    entry.is_regular()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    pub entries: u64,
    pub payload: u64,
    pub metadata: u64,
}

/// ```typescript
/// budget(): Budget
/// ```
pub fn budget() -> Budget {
    Budget::default()
}

fn consume_entry(limits: &mut Budget, entry: &TarEntry<'_>) -> PortResult<()> {
    limits.entries += 1;
    limits.payload = limits.payload.saturating_add(entry.size);
    if limits.entries > MAX_ENTRIES || limits.payload > MAX_ARCHIVE_BYTES {
        return Err(plain("Image archive exceeds the entry or size limit."));
    }
    Ok(())
}

fn metadata(entry: &TarEntry<'_>, limits: &mut Budget) -> PortResult<String> {
    limits.metadata = limits.metadata.saturating_add(entry.size);
    if entry.size > MAX_METADATA_ENTRY_BYTES || limits.metadata > MAX_METADATA_BYTES {
        return Err(plain("Image metadata exceeds the size limit."));
    }
    Ok(String::from_utf8_lossy(entry.data).into_owned())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub config: String,
    pub layers: Vec<String>,
}

/// ```typescript
/// parseManifest(document: unknown): Manifest
/// ```
pub fn parse_manifest(document: &Value) -> PortResult<Manifest> {
    let entries = document.as_array();
    if entries.is_none()
        || entries.is_some_and(|items| items.len() != 1)
        || !entries.and_then(|items| items.first()).is_some_and(object)
    {
        return Err(plain(
            "Expected a docker save archive containing exactly one image and platform.",
        ));
    }
    let entry = entries.and_then(|items| items.first()).unwrap();
    let Some(layers) = entry.get("Layers").and_then(Value::as_array) else {
        return Err(plain("Invalid image layer list."));
    };
    if layers.len() > 128 {
        return Err(plain("Invalid image layer list."));
    }
    let config = archive_path(entry.get("Config").unwrap_or(&Value::Null))?;
    let mut parsed_layers = Vec::new();
    for layer in layers {
        parsed_layers.push(archive_path(layer)?);
    }
    let mut unique = HashSet::new();
    unique.insert("manifest.json".to_owned());
    unique.insert(config.clone());
    for layer in &parsed_layers {
        unique.insert(layer.clone());
    }
    if unique.len() != parsed_layers.len() + 2 {
        return Err(plain("Duplicate image archive member in manifest."));
    }
    Ok(Manifest {
        config,
        layers: parsed_layers,
    })
}

fn read_manifest_from(entries: &[TarEntry<'_>], limits: &mut Budget) -> PortResult<Manifest> {
    for entry in entries {
        consume_entry(limits, entry)?;
        if archive_path(&Value::String(entry.path.clone()))? == "manifest.json" && regular(entry) {
            let text = metadata(entry, limits)?;
            let document = crate::port::offing_error::js_json_parse(&text)?;
            return parse_manifest(&document);
        }
    }
    Err(plain(
        "Missing manifest.json; use docker image save to create the archive.",
    ))
}

#[derive(Clone, Debug, Default)]
struct Layer {
    files: IndexMap<String, String>,
    opaque: HashSet<String>,
    removed: HashSet<String>,
    non_directories: HashSet<String>,
    evidence_directories: HashSet<String>,
}

fn whiteout(layer: &mut Layer, path: &str, name: &str) {
    let parent = posix_dirname(path);
    if name == ".wh..wh..opq" {
        layer.opaque.insert(parent);
    } else {
        layer.removed.insert(posix_join(&parent, &name[4..]));
    }
}

fn read_layer_bytes(bytes: &[u8], limits: &mut Budget) -> PortResult<Layer> {
    let decoded = decode_stream(bytes)?;
    let entries = parse_tar(&decoded)?;
    let mut layer = Layer::default();
    for entry in &entries {
        consume_entry(limits, entry)?;
        let path = archive_path(&Value::String(entry.path.clone()))?;
        let path_str = path.as_str();
        let name = posix_basename(path_str);
        if name.starts_with(".wh.") {
            whiteout(&mut layer, path_str, name);
            continue;
        }
        layer.files.shift_remove(path_str);
        let metadata_file = evidence_file(path_str);
        let binary = RUNTIME_BINARIES.is_match(path_str);
        if entry.is_directory() {
            layer.non_directories.remove(path_str);
            if metadata_file || binary {
                layer.evidence_directories.insert(path_str.to_owned());
            }
            continue;
        }
        layer.evidence_directories.remove(path_str);
        layer.non_directories.insert(path_str.to_owned());
        if !regular(entry) {
            continue;
        }
        if metadata_file {
            let text = metadata(entry, limits)?;
            layer.files.insert(path_str.to_owned(), text);
        } else if binary {
            layer.files.insert(path_str.to_owned(), String::new());
        }
    }
    Ok(layer)
}

fn hidden(layer: &Layer, path: &str) -> bool {
    if layer.removed.contains(path)
        || layer.non_directories.contains(path)
        || layer.evidence_directories.contains(path)
    {
        return true;
    }
    let mut parent = posix_dirname(path);
    loop {
        if layer.opaque.contains(&parent)
            || layer.removed.contains(&parent)
            || layer.non_directories.contains(&parent)
        {
            return true;
        }
        if parent == "." {
            return false;
        }
        parent = posix_dirname(&parent);
    }
}

fn overlay(
    layers: &[String],
    read: &HashMap<String, Layer>,
) -> PortResult<IndexMap<String, String>> {
    let mut files: IndexMap<String, String> = IndexMap::new();
    for path in layers {
        let Some(layer) = read.get(path) else {
            return Err(plain(format!("Missing image layer {path}.")));
        };
        let hidden_keys: Vec<String> = files
            .keys()
            .filter(|existing| hidden(layer, existing))
            .cloned()
            .collect();
        for existing in hidden_keys {
            files.shift_remove(&existing);
        }
        for (name, content) in &layer.files {
            files.insert(name.clone(), content.clone());
        }
    }
    Ok(files)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveContents {
    pub config: Value,
    pub files: IndexMap<String, String>,
}

/// ```typescript
/// readArchive(file: FileHandle): Promise<{ config: Record<string, unknown>; files: Map<string, string> }>
/// ```
pub fn read_archive(path: &str) -> PortResult<ArchiveContents> {
    let stat = std::fs::metadata(path).map_err(|error| {
        plain(crate::port::offing_error::node_fs_error(&error, "stat", path).message)
    })?;
    if !stat.is_file() || stat.len() > MAX_ARCHIVE_BYTES {
        return Err(plain("Expected a regular image archive up to 8 GiB."));
    }
    let bytes = std::fs::read(path).map_err(|error| {
        plain(crate::port::offing_error::node_fs_error(&error, "open", path).message)
    })?;
    let decoded = decode_stream(&bytes)?;
    let entries = parse_tar(&decoded)?;
    let mut limits = budget();
    let manifest = read_manifest_from(&entries, &mut limits)?;
    let mut limits = budget();
    let mut layer_limits = budget();
    let wanted: HashSet<&str> = manifest.layers.iter().map(String::as_str).collect();
    let mut layers: HashMap<String, Layer> = HashMap::new();
    let mut config: Option<Value> = None;
    let mut manifest_seen = false;
    for entry in &entries {
        consume_entry(&mut limits, entry)?;
        let path = archive_path(&Value::String(entry.path.clone()))?;
        if !regular(entry) {
            continue;
        }
        if path == "manifest.json" {
            if manifest_seen {
                return Err(plain("Duplicate image manifest."));
            }
            manifest_seen = true;
        } else if path == manifest.config {
            let text = metadata(entry, &mut limits)?;
            let value = crate::port::offing_error::js_json_parse(&text)?;
            if config.is_some()
                || !object(&value)
                || value.get("os").and_then(Value::as_str) != Some("linux")
            {
                return Err(plain("Expected one Linux image configuration."));
            }
            config = Some(value);
        } else if wanted.contains(path.as_str()) {
            if layers.contains_key(&path) {
                return Err(plain(format!("Duplicate image layer {path}.")));
            }
            layers.insert(path, read_layer_bytes(entry.data, &mut layer_limits)?);
        }
    }
    let Some(config) = config else {
        return Err(plain("Missing image configuration or manifest."));
    };
    if !manifest_seen {
        return Err(plain("Missing image configuration or manifest."));
    }
    let files = overlay(&manifest.layers, &layers)?;
    Ok(ArchiveContents { config, files })
}

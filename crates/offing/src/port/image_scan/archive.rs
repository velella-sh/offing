//! Port of `src/image-scan/archive.ts`.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufReader, Cursor, Read};
use std::rc::Rc;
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
pub struct TarEntry {
    pub path: String,
    pub type_flag: u8,
    pub size: u64,
}

impl TarEntry {
    fn is_directory(&self) -> bool {
        self.type_flag == b'5'
    }

    fn is_regular(&self) -> bool {
        matches!(self.type_flag, b'0' | 0 | b'7')
    }
}

/// ```typescript
/// regular(entry: ReadEntry): boolean
/// ```
pub fn regular(entry: &TarEntry) -> bool {
    entry.is_regular()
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

struct CountingReader<R> {
    inner: R,
    bytes: Rc<Cell<u64>>,
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.bytes.set(self.bytes.get().saturating_add(read as u64));
        Ok(read)
    }
}

struct RatioLimitedReader<R> {
    inner: R,
    compressed: Rc<Cell<u64>>,
    output: u64,
}

impl<R: Read> Read for RatioLimitedReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buffer)?;
        if read == 0 {
            return Ok(0);
        }
        self.output = self.output.saturating_add(read as u64);
        if self.output > MAX_ARCHIVE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Image archive exceeds the entry or size limit.",
            ));
        }
        let compressed = self.compressed.get().max(1);
        if self.output > compressed.saturating_mul(1000) {
            let ratio = self.output as f64 / compressed as f64;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("max decompression ratio exceeded: {ratio:.2} > 1000"),
            ));
        }
        Ok(read)
    }
}

fn decode_stream<'a, R: Read + 'a>(mut reader: R) -> PortResult<Box<dyn Read + 'a>> {
    let mut prefix = Vec::with_capacity(2);
    let mut byte = [0u8; 1];
    while prefix.len() < 2 {
        match reader.read(&mut byte) {
            Ok(0) => break,
            Ok(_) => prefix.push(byte[0]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(plain(error.to_string())),
        }
    }
    let gzip = prefix.len() == 2 && prefix[0] == 0x1f && prefix[1] == 0x8b;
    let stream = Cursor::new(prefix).chain(reader);
    if gzip {
        let compressed = Rc::new(Cell::new(0));
        let counting = CountingReader {
            inner: stream,
            bytes: Rc::clone(&compressed),
        };
        let buffered = BufReader::with_capacity(128 * 1024, counting);
        let decoder = MultiGzDecoder::new(buffered);
        Ok(Box::new(RatioLimitedReader {
            inner: decoder,
            compressed,
            output: 0,
        }))
    } else {
        Ok(Box::new(stream))
    }
}

fn read_exact_or_truncated<R: Read>(reader: &mut R, mut buffer: &mut [u8]) -> PortResult<()> {
    while !buffer.is_empty() {
        match reader.read(buffer) {
            Ok(0) => return Err(plain("Image archive was truncated while reading.")),
            Ok(read) => {
                let (_, rest) = buffer.split_at_mut(read);
                buffer = rest;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(plain(error.to_string())),
        }
    }
    Ok(())
}

fn skip_exact<R: Read>(reader: &mut R, mut remaining: u64) -> PortResult<()> {
    let mut buffer = [0u8; 64 * 1024];
    while remaining > 0 {
        let want = remaining.min(buffer.len() as u64) as usize;
        match reader.read(&mut buffer[..want]) {
            Ok(0) => return Err(plain("Image archive was truncated while reading.")),
            Ok(read) => remaining -= read as u64,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(plain(error.to_string())),
        }
    }
    Ok(())
}

fn skip_padding<R: Read>(reader: &mut R, size: u64) -> PortResult<()> {
    let padding = (512 - size % 512) % 512;
    skip_exact(reader, padding)
}

fn read_block<R: Read>(reader: &mut R, block: &mut [u8; 512]) -> PortResult<bool> {
    let mut filled = 0;
    while filled < block.len() {
        match reader.read(&mut block[filled..]) {
            Ok(0) => return Ok(false),
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(plain(error.to_string())),
        }
    }
    Ok(true)
}

struct BoundedReader<'a, R> {
    inner: &'a mut R,
    remaining: u64,
}

impl<R: Read> Read for BoundedReader<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.remaining == 0 {
            return Ok(0);
        }
        let limit = usize::try_from(self.remaining)
            .unwrap_or(usize::MAX)
            .min(buffer.len());
        let read = self.inner.read(&mut buffer[..limit])?;
        self.remaining -= read as u64;
        Ok(read)
    }
}

struct TarStream<R> {
    reader: R,
    next_path: Option<String>,
}

impl<R: Read> TarStream<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            next_path: None,
        }
    }

    fn next_entry(&mut self) -> PortResult<Option<TarEntry>> {
        loop {
            let mut block = [0u8; 512];
            if !read_block(&mut self.reader, &mut block)? {
                return Ok(None);
            }
            if block.iter().all(|byte| *byte == 0) {
                return Ok(None);
            }
            let mut name = field_text(&block[..100]);
            let prefix = field_text(&block[345..500]);
            if !prefix.is_empty() {
                name = format!("{prefix}/{name}");
            }
            let size = octal_or_binary(&block[124..136]).unwrap_or(0);
            let type_flag = block[156];
            let path = self.next_path.take().unwrap_or(name);
            if !matches!(type_flag, b'L' | b'x' | b'g') {
                return Ok(Some(TarEntry {
                    path,
                    type_flag,
                    size,
                }));
            }
            if size > MAX_TAR_META_BYTES {
                return Err(plain("Image metadata exceeds the size limit."));
            }
            let body = self.read_body(size)?;
            match type_flag {
                b'L' => self.next_path = Some(field_text(&body)),
                _ => {
                    let fields = parse_pax(&body)?;
                    if let Some(path) = fields.get("path") {
                        self.next_path = Some(path.clone());
                    }
                }
            }
        }
    }

    fn read_body(&mut self, size: u64) -> PortResult<Vec<u8>> {
        if size > MAX_ARCHIVE_BYTES {
            return Err(plain("Image archive exceeds the entry or size limit."));
        }
        let length = usize::try_from(size)
            .map_err(|_| plain("Image archive was truncated while reading."))?;
        let mut body = vec![0u8; length];
        read_exact_or_truncated(&mut self.reader, &mut body)?;
        skip_padding(&mut self.reader, size)?;
        Ok(body)
    }

    fn skip_body(&mut self, entry: &TarEntry) -> PortResult<()> {
        skip_exact(&mut self.reader, entry.size)?;
        skip_padding(&mut self.reader, entry.size)
    }

    fn stream_body<T>(
        &mut self,
        size: u64,
        read: impl FnOnce(&mut BoundedReader<'_, R>) -> PortResult<T>,
    ) -> PortResult<T> {
        let value = {
            let mut body = BoundedReader {
                inner: &mut self.reader,
                remaining: size,
            };
            let value = read(&mut body)?;
            let remaining = body.remaining;
            skip_exact(&mut body, remaining)?;
            value
        };
        skip_padding(&mut self.reader, size)?;
        Ok(value)
    }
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

fn consume_entry(limits: &mut Budget, entry: &TarEntry) -> PortResult<()> {
    limits.entries += 1;
    limits.payload = limits.payload.saturating_add(entry.size);
    if limits.entries > MAX_ENTRIES || limits.payload > MAX_ARCHIVE_BYTES {
        return Err(plain("Image archive exceeds the entry or size limit."));
    }
    Ok(())
}

fn metadata<R: Read>(
    entry: &TarEntry,
    limits: &mut Budget,
    tar: &mut TarStream<R>,
) -> PortResult<String> {
    limits.metadata = limits.metadata.saturating_add(entry.size);
    if entry.size > MAX_METADATA_ENTRY_BYTES || limits.metadata > MAX_METADATA_BYTES {
        return Err(plain("Image metadata exceeds the size limit."));
    }
    let body = tar.read_body(entry.size)?;
    Ok(String::from_utf8_lossy(&body).into_owned())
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

fn open_archive(path: &str) -> PortResult<Box<dyn Read>> {
    let file = File::open(path).map_err(|error| {
        plain(crate::port::offing_error::node_fs_error(&error, "open", path).message)
    })?;
    decode_stream(BufReader::with_capacity(128 * 1024, file))
}

fn read_manifest(path: &str) -> PortResult<Manifest> {
    let mut tar = TarStream::new(open_archive(path)?);
    let mut limits = budget();
    while let Some(entry) = tar.next_entry()? {
        consume_entry(&mut limits, &entry)?;
        if archive_path(&Value::String(entry.path.clone()))? == "manifest.json" && regular(&entry) {
            let text = metadata(&entry, &mut limits, &mut tar)?;
            let document = crate::port::offing_error::js_json_parse(&text)?;
            return parse_manifest(&document);
        }
        tar.skip_body(&entry)?;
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

fn read_layer<R: Read>(source: &mut R, limits: &mut Budget) -> PortResult<Layer> {
    let decoded = decode_stream(source)?;
    let mut tar = TarStream::new(decoded);
    let mut layer = Layer::default();
    while let Some(entry) = tar.next_entry()? {
        consume_entry(limits, &entry)?;
        let path = archive_path(&Value::String(entry.path.clone()))?;
        let name = posix_basename(&path).to_owned();
        if name.starts_with(".wh.") {
            whiteout(&mut layer, &path, &name);
            tar.skip_body(&entry)?;
            continue;
        }
        layer.files.shift_remove(&path);
        let metadata_file = evidence_file(&path);
        let binary = RUNTIME_BINARIES.is_match(&path);
        if entry.is_directory() {
            layer.non_directories.remove(&path);
            if metadata_file || binary {
                layer.evidence_directories.insert(path.clone());
            }
            tar.skip_body(&entry)?;
            continue;
        }
        layer.evidence_directories.remove(&path);
        layer.non_directories.insert(path.clone());
        if !entry.is_regular() {
            tar.skip_body(&entry)?;
            continue;
        }
        if metadata_file {
            let text = metadata(&entry, limits, &mut tar)?;
            layer.files.insert(path, text);
        } else if binary {
            tar.skip_body(&entry)?;
            layer.files.insert(path, String::new());
        } else {
            tar.skip_body(&entry)?;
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
    let manifest = read_manifest(path)?;
    let mut tar = TarStream::new(open_archive(path)?);
    let mut limits = budget();
    let mut layer_limits = budget();
    let wanted: HashSet<&str> = manifest.layers.iter().map(String::as_str).collect();
    let mut layers: HashMap<String, Layer> = HashMap::new();
    let mut config: Option<Value> = None;
    let mut manifest_seen = false;
    while let Some(entry) = tar.next_entry()? {
        consume_entry(&mut limits, &entry)?;
        let path = archive_path(&Value::String(entry.path.clone()))?;
        if !regular(&entry) {
            tar.skip_body(&entry)?;
            continue;
        }
        if path == "manifest.json" {
            if manifest_seen {
                return Err(plain("Duplicate image manifest."));
            }
            manifest_seen = true;
            tar.skip_body(&entry)?;
        } else if path == manifest.config {
            let text = metadata(&entry, &mut limits, &mut tar)?;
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
            let layer = tar.stream_body(entry.size, |body| read_layer(body, &mut layer_limits))?;
            layers.insert(path, layer);
        } else {
            tar.skip_body(&entry)?;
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

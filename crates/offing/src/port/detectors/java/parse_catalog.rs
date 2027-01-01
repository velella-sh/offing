//! Port of `src/detectors/java/parse-catalog.ts`.

use super::xml::js_trim;
use crate::port::detectors::rust::toml_lines::strip_comment;
use crate::port::required::CoreResult;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DECLARATIONS: usize = 5000;

static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[\[?([^\]]+)\]\]?$").expect("catalog header"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyDeclaration {
    pub group: String,
    pub artifact: String,
    pub version: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogPluginDeclaration {
    pub alias: String,
    pub id: String,
    pub version: String,
    pub line: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogIndex {
    pub versions: IndexMap<String, String>,
    pub libraries: IndexMap<String, DependencyDeclaration>,
    pub plugins: IndexMap<String, CatalogPluginDeclaration>,
}

pub fn normalize_catalog_alias(alias: &str) -> String {
    js_trim(alias).to_lowercase().replace(['-', '_'], ".")
}

fn strip_outer_quotes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut start = 0;
    let mut end = chars.len();
    if end > start && (chars[start] == '"' || chars[start] == '\'') {
        start += 1;
    }
    if end > start && (chars[end - 1] == '"' || chars[end - 1] == '\'') {
        end -= 1;
    }
    chars[start..end].iter().collect()
}

fn unquote_toml(raw: &str) -> Option<String> {
    let text = js_trim(raw);
    let chars: Vec<char> = text.chars().collect();
    if chars.len() < 2 {
        return None;
    }
    let first = chars[0];
    let last = chars[chars.len() - 1];
    if first == '"' && last == '"' {
        let inner = &chars[1..chars.len() - 1];
        let mut output = String::new();
        let mut index = 0;
        while index < inner.len() {
            if inner[index] == '\\'
                && index + 1 < inner.len()
                && (inner[index + 1] == '"' || inner[index + 1] == '\\')
            {
                output.push(inner[index + 1]);
                index += 2;
            } else {
                output.push(inner[index]);
                index += 1;
            }
        }
        return Some(output);
    }
    if first == '\'' && last == '\'' {
        return Some(chars[1..chars.len() - 1].iter().collect());
    }
    None
}

fn split_top_level(text: &str, separator: char) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut depth: i64 = 0;
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if let Some(active) = quote {
            if ch == '\\' && active == '"' {
                index += 2;
                continue;
            }
            if ch == active {
                quote = None;
            }
            index += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '{' || ch == '[' {
            depth += 1;
        } else if ch == '}' || ch == ']' {
            depth -= 1;
        } else if ch == separator && depth == 0 {
            parts.push(chars[start..index].iter().collect());
            start = index + 1;
        }
        index += 1;
    }
    parts.push(chars[start..].iter().collect());
    parts
}

fn parse_inline_fields(body: &str) -> IndexMap<String, String> {
    let mut fields = IndexMap::new();
    for part in split_top_level(body, ',') {
        let Some(eq) = part.find('=') else {
            continue;
        };
        let key = strip_outer_quotes(js_trim(&part[..eq]));
        let Some(value) = unquote_toml(&part[eq + 1..]) else {
            continue;
        };
        if !key.is_empty() {
            fields.insert(key, value);
        }
    }
    fields
}

fn brace_delta(text: &str) -> i64 {
    let chars: Vec<char> = text.chars().collect();
    let mut delta = 0i64;
    let mut quote: Option<char> = None;
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if let Some(active) = quote {
            if ch == '\\' && active == '"' {
                index += 2;
                continue;
            }
            if ch == active {
                quote = None;
            }
            index += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '{' {
            delta += 1;
        } else if ch == '}' {
            delta -= 1;
        }
        index += 1;
    }
    delta
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Versions,
    Libraries,
    Plugins,
}

fn section_of(header: &str) -> Option<(Section, Option<String>)> {
    let trimmed = js_trim(header);
    let dot = trimmed.find('.');
    let root = js_trim(match dot {
        Some(index) => &trimmed[..index],
        None => trimmed,
    })
    .to_lowercase();
    let section = match root.as_str() {
        "versions" => Section::Versions,
        "libraries" => Section::Libraries,
        "plugins" => Section::Plugins,
        _ => return None,
    };
    let sub_alias = dot.map(|index| strip_outer_quotes(js_trim(&trimmed[index + 1..])));
    match sub_alias.filter(|alias| !alias.is_empty()) {
        Some(alias) => Some((section, Some(alias))),
        None => Some((section, None)),
    }
}

#[derive(Clone, Debug)]
struct RawEntry {
    section: Section,
    alias: String,
    line: usize,
    fields: IndexMap<String, String>,
    scalar: Option<String>,
}

struct Pending {
    section: Section,
    alias: String,
    line: usize,
    buffer: String,
    depth: i64,
}

#[derive(Default)]
struct ScanState {
    section: Option<Section>,
    sub_entry: Option<usize>,
    pending: Option<Pending>,
}

fn add_entry_from_assignment(
    entries: &mut Vec<RawEntry>,
    section: Section,
    alias: String,
    rhs: &str,
    line: usize,
) {
    let chars: Vec<char> = rhs.chars().collect();
    if chars.len() >= 2 && chars[0] == '{' && chars[chars.len() - 1] == '}' {
        let body: String = chars[1..chars.len() - 1].iter().collect();
        entries.push(RawEntry {
            section,
            alias,
            line,
            fields: parse_inline_fields(&body),
            scalar: None,
        });
        return;
    }
    if let Some(scalar) = unquote_toml(rhs) {
        entries.push(RawEntry {
            section,
            alias,
            line,
            fields: IndexMap::new(),
            scalar: Some(scalar),
        });
    }
}

fn finish_pending(state: &mut ScanState, entries: &mut Vec<RawEntry>) {
    let Some(pending) = state.pending.take() else {
        return;
    };
    let body = js_trim(&pending.buffer);
    let chars: Vec<char> = body.chars().collect();
    if chars.len() >= 2 && chars[0] == '{' && chars[chars.len() - 1] == '}' {
        let inner: String = chars[1..chars.len() - 1].iter().collect();
        entries.push(RawEntry {
            section: pending.section,
            alias: pending.alias,
            line: pending.line,
            fields: parse_inline_fields(&inner),
            scalar: None,
        });
    }
}

fn process_header_line(
    state: &mut ScanState,
    entries: &mut Vec<RawEntry>,
    header: &str,
    line_number: usize,
) {
    state.sub_entry = None;
    let Some((section, sub_alias)) = section_of(header) else {
        state.section = None;
        return;
    };
    state.section = Some(section);
    if let Some(alias) = sub_alias {
        entries.push(RawEntry {
            section,
            alias,
            line: line_number,
            fields: IndexMap::new(),
            scalar: None,
        });
        state.sub_entry = Some(entries.len() - 1);
    }
}

fn process_key_value_line(
    state: &mut ScanState,
    entries: &mut Vec<RawEntry>,
    text: &str,
    line_number: usize,
) {
    let Some(section) = state.section else {
        return;
    };
    let Some(eq) = text.find('=') else {
        return;
    };
    let key = strip_outer_quotes(js_trim(&text[..eq]));
    let rhs = js_trim(&text[eq + 1..]).to_owned();
    if key.is_empty() || rhs.is_empty() {
        return;
    }
    if let Some(index) = state.sub_entry {
        if let Some(value) = unquote_toml(&rhs) {
            entries[index].fields.insert(key, value);
        }
        return;
    }
    if rhs.starts_with('{') {
        let depth = brace_delta(&rhs);
        if depth > 0 {
            state.pending = Some(Pending {
                section,
                alias: key,
                line: line_number,
                buffer: rhs,
                depth,
            });
            return;
        }
    }
    add_entry_from_assignment(entries, section, key, &rhs, line_number);
}

fn split_crlf_lf(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(&contents[start..end]);
            start = index + 1;
        }
    }
    lines.push(&contents[start..]);
    lines
}

fn collect_raw_entries(raw_lines: &[&str]) -> Vec<RawEntry> {
    let mut entries = Vec::new();
    let mut state = ScanState::default();
    for (index, raw_line) in raw_lines.iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let stripped = strip_comment(raw_line).unwrap_or_default();
        let text = js_trim(&stripped).to_owned();
        if text.is_empty() {
            continue;
        }
        if let Some(pending) = state.pending.as_mut() {
            pending.buffer.push(' ');
            pending.buffer.push_str(&text);
            pending.depth += brace_delta(&text);
            if pending.depth <= 0 {
                finish_pending(&mut state, &mut entries);
            }
            continue;
        }
        if let Some(captures) = HEADER.captures(&text) {
            let header = captures.get(1).map(|m| m.as_str()).unwrap_or("");
            process_header_line(&mut state, &mut entries, header, index + 1);
            continue;
        }
        process_key_value_line(&mut state, &mut entries, &text, index + 1);
    }
    entries
}

fn resolve_version_field(
    fields: &IndexMap<String, String>,
    versions: &IndexMap<String, String>,
) -> Option<String> {
    let direct = fields
        .get("version")
        .or_else(|| fields.get("version.require"))
        .or_else(|| fields.get("version.prefer"));
    if let Some(direct) = direct {
        return Some(direct.clone());
    }
    let reference = fields.get("version.ref")?;
    versions.get(&normalize_catalog_alias(reference)).cloned()
}

fn build_versions_map(entries: &[RawEntry]) -> IndexMap<String, String> {
    let mut versions = IndexMap::new();
    for entry in entries {
        if entry.section != Section::Versions {
            continue;
        }
        let value = entry
            .scalar
            .as_ref()
            .or_else(|| entry.fields.get("require"))
            .or_else(|| entry.fields.get("prefer"))
            .or_else(|| entry.fields.get("strictly"));
        if let Some(value) = value
            && !value.is_empty()
        {
            versions.insert(normalize_catalog_alias(&entry.alias), value.clone());
        }
    }
    versions
}

fn nonempty_option(value: Option<&String>) -> Option<String> {
    value.filter(|text| !text.is_empty()).cloned()
}

fn to_library(
    entry: &RawEntry,
    versions: &IndexMap<String, String>,
) -> Option<DependencyDeclaration> {
    if let Some(scalar) = &entry.scalar {
        let parts: Vec<&str> = scalar.split(':').collect();
        if parts.len() != 3 || parts[0].is_empty() || parts[1].is_empty() || parts[2].is_empty() {
            return None;
        }
        return Some(DependencyDeclaration {
            group: parts[0].to_owned(),
            artifact: parts[1].to_owned(),
            version: parts[2].to_owned(),
            line: entry.line,
        });
    }
    let mut group = nonempty_option(entry.fields.get("group"));
    let mut artifact = nonempty_option(entry.fields.get("name"));
    if let Some(module) = entry.fields.get("module")
        && (group.is_none() || artifact.is_none())
    {
        let mut parts = module.split(':');
        let mod_group = parts.next().unwrap_or("");
        let mod_name = parts.next().unwrap_or("");
        if !mod_group.is_empty() && !mod_name.is_empty() {
            group = Some(mod_group.to_owned());
            artifact = Some(mod_name.to_owned());
        }
    }
    let version = resolve_version_field(&entry.fields, versions);
    Some(DependencyDeclaration {
        group: group?,
        artifact: artifact?,
        version: version.filter(|value| !value.is_empty())?,
        line: entry.line,
    })
}

fn to_plugin(
    entry: &RawEntry,
    versions: &IndexMap<String, String>,
) -> Option<CatalogPluginDeclaration> {
    if let Some(scalar) = &entry.scalar {
        let colon = scalar.find(':')?;
        if colon == 0 {
            return None;
        }
        let id = &scalar[..colon];
        let version = &scalar[colon + 1..];
        if id.is_empty() || version.is_empty() {
            return None;
        }
        return Some(CatalogPluginDeclaration {
            alias: entry.alias.clone(),
            id: id.to_owned(),
            version: version.to_owned(),
            line: entry.line,
        });
    }
    let id = nonempty_option(entry.fields.get("id"))?;
    let version =
        resolve_version_field(&entry.fields, versions).filter(|value| !value.is_empty())?;
    Some(CatalogPluginDeclaration {
        alias: entry.alias.clone(),
        id,
        version,
        line: entry.line,
    })
}

pub fn parse_catalog_index(contents: &str) -> CatalogIndex {
    let mut index = CatalogIndex::default();
    if contents.len() > MAXIMUM_INPUT_BYTES || contents.contains('\0') {
        return index;
    }
    let raw_lines = split_crlf_lf(contents);
    let entries = collect_raw_entries(&raw_lines);
    let versions = build_versions_map(&entries);
    let mut total = 0usize;
    for entry in &entries {
        if total >= MAXIMUM_DECLARATIONS {
            break;
        }
        match entry.section {
            Section::Libraries => {
                if let Some(library) = to_library(entry, &versions) {
                    index
                        .libraries
                        .insert(normalize_catalog_alias(&entry.alias), library);
                    total += 1;
                }
            }
            Section::Plugins => {
                if let Some(plugin) = to_plugin(entry, &versions) {
                    index
                        .plugins
                        .insert(normalize_catalog_alias(&entry.alias), plugin);
                    total += 1;
                }
            }
            Section::Versions => {}
        }
    }
    index.versions = versions;
    index
}

pub fn parse_catalog(contents: &str) -> CoreResult<Vec<Value>> {
    let index = parse_catalog_index(contents);
    let mut found: Vec<(usize, Value)> = Vec::new();
    for library in index.libraries.values() {
        found.push((
            library.line,
            json!({
                "kind": "dependency",
                "group": library.group,
                "artifact": library.artifact,
                "version": library.version,
                "line": library.line as u64,
            }),
        ));
    }
    for plugin in index.plugins.values() {
        found.push((
            plugin.line,
            json!({
                "kind": "catalog-plugin",
                "alias": plugin.alias,
                "id": plugin.id,
                "version": plugin.version,
                "line": plugin.line as u64,
            }),
        ));
    }
    found.sort_by_key(|(line, _)| *line);
    Ok(found.into_iter().map(|(_, value)| value).collect())
}

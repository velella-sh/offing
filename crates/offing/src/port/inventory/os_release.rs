//! Port of `src/inventory/os-release.ts`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::required::js_trim;

use super::types::{InventoryItem, StaticImporter};

pub const OS_RELEASE_IMPORTER_ID: &str = "os-release";

#[derive(Clone, Debug, PartialEq)]
pub struct OsReleaseValue {
    pub value: String,
    /// One-based line in the file the value was read from.
    pub line: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OsReleaseBlock {
    pub host: Option<String>,
    pub values: IndexMap<String, OsReleaseValue>,
}

static HOST_HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^### host:\s*(.*\S)\s*$").expect("host header regex"));
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:export\s+)?([A-Z][A-Z0-9_]*)\s*=\s*(.*?)\s*$").expect("field regex")
});
static SAFE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9._-]*$").expect("safe id regex"));
static RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+(?:\.\d+)*$").expect("release regex"));

/// ```typescript
/// unquote(value: string): string
/// ```
pub fn unquote(value: &str) -> String {
    let Some(quote) = value.chars().next() else {
        return String::new();
    };
    if value.len() >= 2
        && (quote == '"' || quote == '\'')
        && value.ends_with(quote)
        && value.len() > quote.len_utf8()
    {
        value[quote.len_utf8()..value.len() - quote.len_utf8()].to_owned()
    } else {
        value.to_owned()
    }
}

/// ```typescript
/// readValues(lines: readonly string[], firstLine: number): Map<string, OsReleaseValue>
/// ```
pub fn read_values(lines: &[String], first_line: u64) -> IndexMap<String, OsReleaseValue> {
    let mut values = IndexMap::new();
    for (index, text) in lines.iter().enumerate() {
        let Some(captures) = FIELD.captures(text) else {
            continue;
        };
        let Some(key) = captures.get(1).map(|capture| capture.as_str()) else {
            continue;
        };
        let Some(value) = captures.get(2).map(|capture| capture.as_str()) else {
            continue;
        };
        if values.contains_key(key) {
            continue;
        }
        values.insert(
            key.to_owned(),
            OsReleaseValue {
                value: unquote(value),
                line: first_line + index as u64,
            },
        );
    }
    values
}

fn split_lines(text: &str) -> Vec<String> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect()
}

/// ```typescript
/// parseOsReleaseDocument(text: string): OsReleaseBlock[]
/// ```
pub fn parse_os_release_document(text: &str) -> Vec<OsReleaseBlock> {
    let lines = split_lines(text);
    let headers: Vec<(String, usize)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            HOST_HEADER
                .captures(line)
                .and_then(|captures| captures.get(1))
                .map(|host| (js_trim(host.as_str()).to_owned(), index))
        })
        .collect();
    if headers.is_empty() {
        let values = read_values(&lines, 1);
        return if values.is_empty() {
            Vec::new()
        } else {
            vec![OsReleaseBlock { host: None, values }]
        };
    }
    headers
        .iter()
        .enumerate()
        .map(|(position, (host, index))| {
            let end = headers
                .get(position + 1)
                .map(|(_, next)| *next)
                .unwrap_or(lines.len());
            let values = read_values(&lines[index + 1..end], *index as u64 + 2);
            OsReleaseBlock {
                host: Some(host.clone()),
                values,
            }
        })
        .collect()
}

/// ```typescript
/// distributionOf(block: OsReleaseBlock): string | undefined
/// ```
pub fn distribution_of(block: &OsReleaseBlock) -> Option<String> {
    let id = block.values.get("ID")?.value.trim().to_lowercase();
    SAFE_ID.is_match(&id).then_some(id)
}

/// ```typescript
/// configuredRelease(block: OsReleaseBlock): OsReleaseValue | undefined
/// ```
pub fn configured_release(block: &OsReleaseBlock) -> Option<&OsReleaseValue> {
    let release = block.values.get("VERSION_ID")?;
    (!release.value.trim().is_empty()).then_some(release)
}

/// ```typescript
/// releaseOf(block: OsReleaseBlock): OsReleaseValue | undefined
/// ```
pub fn release_of(block: &OsReleaseBlock) -> Option<&OsReleaseValue> {
    let release = configured_release(block)?;
    RELEASE.is_match(release.value.trim()).then_some(release)
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    let Some(text) = document.as_str() else {
        return false;
    };
    parse_os_release_document(text)
        .iter()
        .any(|block| distribution_of(block).is_some() && configured_release(block).is_some())
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let Some(text) = document.as_str() else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for block in parse_os_release_document(text) {
        let Some(id) = distribution_of(&block) else {
            continue;
        };
        let Some(release) = release_of(&block) else {
            continue;
        };
        let line = release.line;
        let version = release.value.trim().to_owned();
        let resource = block.host.clone().unwrap_or_else(|| {
            std::path::Path::new(file)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| file.to_owned())
        });
        output.push(InventoryItem {
            importer: OS_RELEASE_IMPORTER_ID.into(),
            file: file.to_owned(),
            pointer: format!("line:{line}"),
            resource,
            purl: format!("pkg:generic/{id}"),
            version: Some(version),
        });
    }
    output
}

fn detect_import(document: &Value, _file: &str) -> bool {
    detect(document)
}

fn items_import(document: &Value, file: &str) -> Vec<InventoryItem> {
    items(document, file)
}

pub fn importer() -> StaticImporter {
    StaticImporter {
        id: OS_RELEASE_IMPORTER_ID,
        registries: &["container"],
        detect: detect_import,
        items: items_import,
    }
}

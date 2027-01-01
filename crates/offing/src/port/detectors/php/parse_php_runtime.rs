//! Port of `src/detectors/php/parse-php-runtime.ts`.

use crate::port::required::{CoreResult, js_trim};
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub static PINNED_PHP_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:php-)?[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)?$").expect("php version")
});

fn split_crlf_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

pub fn parse_php_version(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let value = js_trim(raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        if !PINNED_PHP_VERSION.is_match(value) {
            return Ok(Vec::new());
        }
        declarations.push(json!({"value": value, "line": (index + 1) as f64}));
    }
    if declarations.len() == 1 {
        Ok(declarations)
    } else {
        Ok(Vec::new())
    }
}

pub fn parse_tool_versions(contents: &str) -> CoreResult<Vec<Value>> {
    let entries = parse_tool_version_entries(
        contents,
        Some(&json!({"maxBytes": MAXIMUM_INPUT_BYTES, "maxLine": MAXIMUM_LINE_LENGTH})),
    )?;
    let mut declarations = Vec::new();
    for entry in entries {
        if entry.get("tool").and_then(Value::as_str) != Some("php") {
            continue;
        }
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let versions: Vec<&str> = entry
            .get("versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !versions
            .iter()
            .all(|value| PINNED_PHP_VERSION.is_match(value))
        {
            continue;
        }
        for value in versions {
            declarations.push(json!({"value": value, "line": line}));
        }
    }
    Ok(declarations)
}

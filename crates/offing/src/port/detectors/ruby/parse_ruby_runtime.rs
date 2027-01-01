//! Port of `src/detectors/ruby/parse-ruby-runtime.ts`.

use crate::port::detectors::java::parse_pins::parse_tool_version_entries;
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

pub static PINNED_RUBY_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:ruby-)?[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)*(?:p[0-9]+)?$")
        .expect("pinned ruby version")
});

pub(super) fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub(super) fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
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

pub fn parse_ruby_version(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let value = js_trim(raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        if !PINNED_RUBY_VERSION.is_match(value) {
            return Vec::new();
        }
        declarations.push(json!({"value": value, "line": (index + 1) as u64}));
    }
    if declarations.len() == 1 {
        declarations
    } else {
        Vec::new()
    }
}

pub fn parse_tool_versions(contents: &str) -> CoreResult<Vec<Value>> {
    let options = json!({
        "maxBytes": MAXIMUM_INPUT_BYTES,
        "maxLine": MAXIMUM_LINE_LENGTH,
    });
    let entries = parse_tool_version_entries(contents, Some(&options))?;
    let mut declarations = Vec::new();
    for (index, entry) in entries.into_iter().enumerate() {
        let tool = entry.get("tool").and_then(Value::as_str).unwrap_or("");
        if tool != "ruby" {
            continue;
        }
        let versions = entry
            .get("versions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if !versions.iter().all(|version| {
            version
                .as_str()
                .is_some_and(|text| PINNED_RUBY_VERSION.is_match(text))
        }) {
            continue;
        }
        let line = entry.get("line").cloned().unwrap_or(json!(index + 1));
        for version in versions {
            declarations.push(json!({"value": version, "line": line.clone()}));
        }
    }
    Ok(declarations)
}

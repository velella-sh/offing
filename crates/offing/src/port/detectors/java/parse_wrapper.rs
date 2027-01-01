//! Port of `src/detectors/java/parse-wrapper.ts`.

use super::xml::is_js_whitespace;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 64 * 1024;
pub const MAXIMUM_VALUE_LENGTH: usize = 2048;

static DISTRIBUTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)gradle-([0-9]+(?:\.[0-9]+){1,2}(?:-[A-Za-z0-9.]+)*)-(?:bin|all)\.zip$")
        .expect("distribution url")
});
static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^((?:[^=:\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}\\]|\\.)+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*[=:\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}][\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*([^\n\r\x{2028}\x{2029}]*)$").expect("wrapper separator")
});

fn trim_start_js(text: &str) -> &str {
    text.trim_start_matches(is_js_whitespace)
}

fn trim_end_js(text: &str) -> &str {
    text.trim_end_matches(is_js_whitespace)
}

fn split_legacy_newlines(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\r' {
            lines.push(&contents[start..index]);
            if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                index += 2;
            } else {
                index += 1;
            }
            start = index;
        } else if bytes[index] == b'\n' {
            lines.push(&contents[start..index]);
            index += 1;
            start = index;
        } else {
            index += 1;
        }
    }
    lines.push(&contents[start..]);
    lines
}

fn has_continuation(text: &str) -> bool {
    let trailing = text
        .chars()
        .rev()
        .take_while(|character| *character == '\\')
        .count();
    trailing % 2 == 1
}

fn replace_escapes(url: &str) -> String {
    let chars: Vec<char> = url.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '\\' && index + 1 < chars.len() && chars[index + 1] != '\n' {
            output.push(chars[index + 1]);
            index += 2;
            continue;
        }
        output.push(chars[index]);
        index += 1;
    }
    output
}

pub fn parse_wrapper(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES || contents.contains('\0') {
        return Vec::new();
    }
    let lines = split_legacy_newlines(contents);
    let mut found: Option<(String, usize)> = None;
    let mut index = 0usize;
    while index < lines.len() {
        let start = index + 1;
        let mut text = trim_start_js(lines[index]).to_owned();
        if text.is_empty() || text.starts_with('#') || text.starts_with('!') {
            index += 1;
            continue;
        }
        while has_continuation(&text) && index + 1 < lines.len() {
            index += 1;
            let mut trimmed = text[..text.len() - 1].to_owned();
            trimmed.push_str(trim_start_js(lines[index]));
            text = trimmed;
        }
        if let Some(captures) = SEPARATOR.captures(&text)
            && captures.get(1).map(|m| m.as_str()) == Some("distributionUrl")
        {
            let value = captures.get(2).map(|m| m.as_str()).unwrap_or("");
            found = Some((trim_end_js(value).to_owned(), start));
        }
        index += 1;
    }
    let Some((value, line)) = found else {
        return Vec::new();
    };
    if value.is_empty() || value.encode_utf16().count() > MAXIMUM_VALUE_LENGTH {
        return Vec::new();
    }
    let url = replace_escapes(&value);
    let Some(version) = DISTRIBUTION
        .captures(&url)
        .and_then(|captures| captures.get(1).map(|m| m.as_str().to_owned()))
    else {
        return Vec::new();
    };
    vec![json!({
        "kind": "gradle-wrapper",
        "value": version,
        "url": url,
        "line": line as u64,
    })]
}

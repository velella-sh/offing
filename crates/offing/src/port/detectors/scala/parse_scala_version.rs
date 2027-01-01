//! Port of `src/detectors/scala/parse-scala-version.ts`.

use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

pub static PINNED_SCALA_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$").expect("pinned scala version")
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

pub(super) fn strip_hash_comment(text: &str) -> &str {
    let last_terminator = text
        .char_indices()
        .rev()
        .find(|(_, character)| matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        .map(|(index, _)| index);
    match text.char_indices().find(|(index, character)| {
        *character == '#' && last_terminator.is_none_or(|position| position < *index)
    }) {
        Some((index, _)) => &text[..index],
        None => text,
    }
}

pub(crate) fn split_crlf_lf(contents: &str) -> Vec<&str> {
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

pub fn parse_scala_version(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let text = js_trim(strip_hash_comment(raw_line));
        if text.is_empty() {
            continue;
        }
        if !PINNED_SCALA_VERSION.is_match(text) {
            return Vec::new();
        }
        declarations.push(json!({"value": text, "line": (index + 1) as u64}));
    }
    if declarations.len() == 1 {
        declarations
    } else {
        Vec::new()
    }
}

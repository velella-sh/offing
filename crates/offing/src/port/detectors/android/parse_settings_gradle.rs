//! Port of `src/detectors/android/parse-settings-gradle.ts`.

use super::gradle_scan::{LineIndex, blank_overlong_lines_units, mask_gradle_source_units};
use crate::port::detectors::package_support::locale_cmp;
use serde_json::{Value, json};

pub use super::gradle_scan::{MAXIMUM_DECLARATIONS, MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};

const MAXIMUM_INTER_TOKEN_WHITESPACE: usize = 256;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn from_units(value: &[u16]) -> String {
    String::from_utf16_lossy(value)
}

fn is_word(unit: u16) -> bool {
    (0x30..=0x39).contains(&unit)
        || (0x41..=0x5a).contains(&unit)
        || (0x61..=0x7a).contains(&unit)
        || unit == 0x5f
}

fn plugin_kind(id: &str) -> Option<&'static str> {
    match id {
        "com.android.application" | "com.android.library" => Some("agp"),
        "org.jetbrains.kotlin.android" => Some("kotlin-android"),
        _ => None,
    }
}

fn is_ws(code: u16) -> bool {
    code == 0x20 || code == 0x09 || code == 0x0d || code == 0x0a
}

fn skip_whitespace(source: &[u16], offset: usize) -> Option<usize> {
    let mut index = offset;
    while index < source.len() && is_ws(source[index]) {
        if index.saturating_sub(offset) >= MAXIMUM_INTER_TOKEN_WHITESPACE {
            return None;
        }
        index += 1;
    }
    Some(index)
}

fn read_quoted(source: &[u16], offset: usize) -> Option<(String, usize)> {
    let quote = *source.get(offset)?;
    if quote != 0x22 && quote != 0x27 {
        return None;
    }
    let mut position = offset + 1;
    let mut value = Vec::new();
    while position < source.len() {
        let code = source[position];
        if code == 0x0a {
            return None;
        }
        if code == 0x5c {
            if position + 1 >= source.len() {
                return None;
            }
            value.push(source[position + 1]);
            position += 2;
            continue;
        }
        if code == quote {
            return Some((from_units(&value), position + 1));
        }
        value.push(source[position]);
        position += 1;
    }
    None
}

fn skip_optional_token(source: &[u16], offset: usize, token: u16) -> Option<usize> {
    let index = skip_whitespace(source, offset)?;
    if source.get(index).copied() != Some(token) {
        return Some(index);
    }
    skip_whitespace(source, index + 1)
}

fn is_identifier_code(code: u16) -> bool {
    (0x41..=0x5a).contains(&code)
        || (0x61..=0x7a).contains(&code)
        || code == 0x5f
        || (0x30..=0x39).contains(&code)
}

fn after_version_keyword(source: &[u16], index: usize) -> Option<usize> {
    let keyword: Vec<u16> = "version".encode_utf16().collect();
    if index + keyword.len() > source.len() || source[index..index + keyword.len()] != keyword[..] {
        return None;
    }
    let end = index + keyword.len();
    if end < source.len() && is_identifier_code(source[end]) {
        return None;
    }
    Some(end)
}

fn read_version_literal(source: &[u16], index: usize) -> Option<String> {
    let (value, _end) = read_quoted(source, index)?;
    if value.contains('$') || !super::gradle_scan::is_literal_version(&value) {
        return None;
    }
    Some(value)
}

fn read_plugin_pin(source: &[u16], after_id: usize) -> Option<(&'static str, String)> {
    let id_start = skip_optional_token(source, after_id, 0x28)?;
    let (id, id_end) = read_quoted(source, id_start)?;
    let kind = plugin_kind(&id)?;
    let keyword_start = skip_optional_token(source, id_end, 0x29)?;
    let after_version = after_version_keyword(source, keyword_start)?;
    let version_start = skip_optional_token(source, after_version, 0x28)?;
    let value = read_version_literal(source, version_start)?;
    Some((kind, value))
}

struct Entry {
    kind: &'static str,
    value: String,
    line: usize,
}

pub fn parse_android_settings_gradle(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES || contents.contains('\0') {
        return Vec::new();
    }
    let source = units(contents);
    let Some(masked_raw) = mask_gradle_source_units(&source) else {
        return Vec::new();
    };
    let masked = blank_overlong_lines_units(&masked_raw);
    let line_index = LineIndex::from_units(&masked);

    let mut found: Vec<Entry> = Vec::new();
    let mut index = 0;
    while index < masked.len() && found.len() < MAXIMUM_DECLARATIONS {
        if !is_word(masked[index]) || (index > 0 && is_word(masked[index - 1])) {
            index += 1;
            continue;
        }
        let mut end = index;
        while end < masked.len() && is_word(masked[end]) {
            end += 1;
        }
        let word = from_units(&masked[index..end]);
        if word == "id" {
            let absolute = index;
            if line_index.line_length_at(absolute) <= MAXIMUM_LINE_LENGTH
                && let Some((kind, value)) = read_plugin_pin(&source, absolute + 2)
            {
                found.push(Entry {
                    kind,
                    value,
                    line: line_index.line_at(absolute),
                });
            }
        }
        index = end;
    }
    found.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then_with(|| locale_cmp(left.kind, right.kind))
    });
    found
        .into_iter()
        .map(|entry| {
            json!({
                "kind": entry.kind,
                "value": entry.value,
                "line": entry.line as u64,
            })
        })
        .collect()
}

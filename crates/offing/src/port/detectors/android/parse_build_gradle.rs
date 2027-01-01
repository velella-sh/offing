//! Port of `src/detectors/android/parse-build-gradle.ts`.

use super::gradle_scan::{LineIndex, blank_overlong_lines_units, mask_gradle_source_units};
use crate::port::detectors::package_support::locale_cmp;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub use super::gradle_scan::{MAXIMUM_DECLARATIONS, MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};

static DOTTED_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+(?:\.[0-9]+)*$").expect("dotted version"));
static INTEGER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9]+$").expect("integer"));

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

fn is_js_space(unit: u16) -> bool {
    matches!(
        unit,
        0x20 | 0x09
            | 0x0a
            | 0x0b
            | 0x0c
            | 0x0d
            | 0xa0
            | 0x1680
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x3000
            | 0xfeff
    ) || (0x2000..=0x200a).contains(&unit)
}

fn starts_units(source: &[u16], index: usize, needle: &[u16]) -> bool {
    index + needle.len() <= source.len() && source[index..index + needle.len()] == *needle
}

fn matches_ascii(source: &[u16], index: usize, text: &str) -> bool {
    let bytes = text.as_bytes();
    index + bytes.len() <= source.len()
        && bytes
            .iter()
            .enumerate()
            .all(|(offset, byte)| source[index + offset] == u16::from(*byte))
}

fn find_android_opener(source: &[u16], from: usize) -> Option<(usize, usize, usize)> {
    let mut index = from;
    while index < source.len() {
        if matches_ascii(source, index, "android")
            && (index == 0 || !is_word(source[index - 1]))
            && (index + 7 >= source.len() || !is_word(source[index + 7]))
        {
            let mut cursor = index + 7;
            while cursor < source.len() && is_js_space(source[cursor]) {
                cursor += 1;
            }
            if cursor < source.len() && source[cursor] == 0x7b {
                return Some((index, cursor + 1, cursor));
            }
        }
        index += 1;
    }
    None
}

fn android_blocks(masked: &[u16]) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut search = 0;
    while let Some((_start, match_end, open_brace)) = find_android_opener(masked, search) {
        let mut depth = 1usize;
        let mut index = open_brace + 1;
        while index < masked.len() && depth > 0 {
            let character = masked[index];
            if character == 0x7b {
                depth += 1;
            } else if character == 0x7d {
                depth -= 1;
                if depth == 0 {
                    blocks.push((open_brace, index + 1));
                    break;
                }
            }
            index += 1;
        }
        search = match_end;
    }
    blocks
}

fn kind_for(keyword: &str) -> Option<&'static str> {
    match keyword {
        "compileSdk" | "compileSdkVersion" => Some("compileSdk"),
        "minSdk" | "minSdkVersion" => Some("minSdk"),
        "targetSdk" | "targetSdkVersion" => Some("targetSdk"),
        "buildToolsVersion" => Some("buildToolsVersion"),
        _ => None,
    }
}

fn is_space(code: u16) -> bool {
    code == 0x20 || code == 0x09 || code == 0x0d
}

fn at_comment(source: &[u16], offset: usize) -> bool {
    starts_units(source, offset, &[0x2f, 0x2f]) || starts_units(source, offset, &[0x2f, 0x2a])
}

fn skip_spaces(source: &[u16], from: usize) -> usize {
    let mut index = from;
    while index < source.len() && is_space(source[index]) {
        index += 1;
    }
    index
}

fn literal_start(source: &[u16], offset: usize) -> (usize, bool) {
    let index = skip_spaces(source, offset);
    if index < source.len() && source[index] == 0x3d {
        return (skip_spaces(source, index + 1), false);
    }
    if index < source.len() && source[index] == 0x28 {
        return (skip_spaces(source, index + 1), true);
    }
    (index, false)
}

fn read_quoted(source: &[u16], start: usize) -> Option<(String, usize)> {
    let quote = *source.get(start)?;
    let mut position = start + 1;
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
        if source[position] == quote {
            position += 1;
            break;
        }
        value.push(source[position]);
        position += 1;
    }
    Some((from_units(&value), position))
}

fn has_valid_trail(source: &[u16], end: usize, in_parens: bool) -> bool {
    let trail = skip_spaces(source, end);
    if in_parens {
        if trail >= source.len() || source[trail] != 0x29 {
            return false;
        }
        let after_paren = skip_spaces(source, trail + 1);
        if after_paren >= source.len() {
            return true;
        }
        let next = source[after_paren];
        return next == 0x0a || next == 0x3b || next == 0x7d || at_comment(source, after_paren);
    }
    if trail >= source.len() {
        return true;
    }
    let next = source[trail];
    next == 0x0a || next == 0x3b || next == 0x7d || at_comment(source, trail)
}

fn read_bare_number(source: &[u16], start: usize, in_parens: bool) -> Option<String> {
    let mut position = start;
    while position < source.len() && (0x30..=0x39).contains(&source[position]) {
        position += 1;
    }
    if has_valid_trail(source, position, in_parens) {
        Some(from_units(&source[start..position]))
    } else {
        None
    }
}

fn is_quote(code: u16) -> bool {
    code == 0x22 || code == 0x27
}

fn is_terminator(code: u16) -> bool {
    code == 0x0a || code == 0x3b || code == 0x7d
}

fn read_build_tools_literal(source: &[u16], index: usize, in_parens: bool) -> Option<String> {
    if !is_quote(*source.get(index)?) {
        return None;
    }
    let (value, end) = read_quoted(source, index)?;
    if end == 0 || source[end - 1] != source[index] {
        return None;
    }
    if !has_valid_trail(source, end, in_parens) {
        return None;
    }
    if !value.contains('$') && DOTTED_VERSION.is_match(&value) {
        Some(value)
    } else {
        None
    }
}

fn read_sdk_number_literal(source: &[u16], index: usize, in_parens: bool) -> Option<String> {
    let start_code = *source.get(index)?;
    if is_quote(start_code) {
        let (value, end) = read_quoted(source, index)?;
        if !has_valid_trail(source, end, in_parens) {
            return None;
        }
        return if !value.contains('$') && INTEGER.is_match(&value) {
            Some(value)
        } else {
            None
        };
    }
    if !(0x30..=0x39).contains(&start_code) {
        return None;
    }
    read_bare_number(source, index, in_parens)
}

fn read_literal(source: &[u16], offset: usize, kind: &str) -> Option<String> {
    let (index, in_parens) = literal_start(source, offset);
    if index >= source.len() || at_comment(source, index) || is_terminator(source[index]) {
        return None;
    }
    if kind == "buildToolsVersion" {
        read_build_tools_literal(source, index, in_parens)
    } else {
        read_sdk_number_literal(source, index, in_parens)
    }
}

struct Entry {
    kind: &'static str,
    value: String,
    line: usize,
}

pub fn parse_android_build_gradle(contents: &str) -> Vec<Value> {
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
    for (block_start, block_end) in android_blocks(&masked) {
        let block = &masked[block_start..block_end];
        let mut index = 0;
        while index < block.len() {
            if !is_word(block[index]) || (index > 0 && is_word(block[index - 1])) {
                index += 1;
                continue;
            }
            let mut end = index;
            while end < block.len() && is_word(block[end]) {
                end += 1;
            }
            let word = from_units(&block[index..end]);
            let absolute = block_start + index;
            if let Some(kind) = kind_for(&word)
                && !(absolute > 0 && masked[absolute - 1] == 0x2e)
            {
                if line_index.line_length_at(absolute) > MAXIMUM_LINE_LENGTH {
                    index = end;
                    continue;
                }
                if let Some(value) = read_literal(&source, absolute + (end - index), kind)
                    && found.len() < MAXIMUM_DECLARATIONS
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

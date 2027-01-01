//! Port of `src/detectors/swift/parse-package-swift.ts`.

use crate::port::detectors::special_support::{js_space_pattern, split_crlf_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static TOOLS_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r"^\s*//\s*swift-tools-version:\s*([0-9]+(?:\.[0-9]+)*)\s*$",
    ))
    .expect("tools version")
});
static PACKAGE_CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\.package\s*\(")).expect("package call"));
static URL_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r#"\burl\s*:\s*("(?:[^"\\]|\\.)*")"#)).expect("url field")
});
static FROM_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r#"\bfrom\s*:\s*("(?:[^"\\]|\\.)*")"#)).expect("from field")
});
static EXACT_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r#"\bexact\s*:\s*("(?:[^"\\]|\\.)*")"#)).expect("exact field")
});
static DYNAMIC_BODY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"`|\\\(|Version\s*\(")).expect("dynamic body"));
static PATH_LIKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"\b(?:path|branch|revision)\s*:")).expect("path like")
});
static RANGE_LIKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r"\.\.\<?|\.(?:upToNextMajor|upToNextMinor)\s*\(",
    ))
    .expect("range like")
});

fn blank_chars(contents: &[char], from: usize, to: usize) -> String {
    let mut output = String::new();
    let mut index = from;
    while index < to {
        let character = contents[index];
        if character == '\n' || character == '\r' {
            output.push(character);
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end < to && contents[end] != '\n' && contents[end] != '\r' {
            end += 1;
        }
        for character in &contents[index..end] {
            for _ in 0..character.len_utf16() {
                output.push(' ');
            }
        }
        index = end;
    }
    output
}

pub fn blank_preserving_newlines(contents: &str, from: f64, to: f64) -> String {
    let units: Vec<u16> = contents.encode_utf16().collect();
    let len = units.len();
    let from = if from.is_finite() && from > 0.0 {
        (from as usize).min(len)
    } else {
        0
    };
    let to = if to.is_finite() && to > 0.0 {
        (to as usize).min(len)
    } else {
        0
    };
    let mut output = String::new();
    let mut index = from;
    while index < to {
        let unit = units[index];
        if unit == b'\n' as u16 || unit == b'\r' as u16 {
            output.push(char::from_u32(unit as u32).unwrap_or(' '));
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end < to && units[end] != b'\n' as u16 && units[end] != b'\r' as u16 {
            end += 1;
        }
        for _ in index..end {
            output.push(' ');
        }
        index = end;
    }
    output
}

enum StripMode {
    Code,
    LineComment,
    Block,
    LineString,
    MultiString,
}

pub fn strip_block_comments(contents: &str) -> String {
    let chars: Vec<char> = contents.chars().collect();
    let len = chars.len();
    let mut chunks: Vec<String> = Vec::new();
    let mut index = 0usize;
    let mut keep_start = 0usize;
    let mut depth = 0usize;
    let mut mode = StripMode::Code;

    while index < len {
        match mode {
            StripMode::Code => {
                let character = chars[index];
                let next = chars.get(index + 1).copied();
                let next2 = chars.get(index + 2).copied();
                if character == '/' && next == Some('/') {
                    mode = StripMode::LineComment;
                    index += 2;
                } else if character == '/' && next == Some('*') {
                    if index > keep_start {
                        chunks.push(chars[keep_start..index].iter().collect());
                    }
                    chunks.push("  ".to_owned());
                    keep_start = index + 2;
                    mode = StripMode::Block;
                    depth = 1;
                    index += 2;
                } else if character == '"' && next == Some('"') && next2 == Some('"') {
                    mode = StripMode::MultiString;
                    index += 3;
                } else if character == '"' {
                    mode = StripMode::LineString;
                    index += 1;
                } else {
                    index += 1;
                }
            }
            StripMode::LineComment => {
                let character = chars[index];
                if character == '\n' || character == '\r' {
                    mode = StripMode::Code;
                }
                index += 1;
            }
            StripMode::Block => {
                let character = chars[index];
                let next = chars.get(index + 1).copied();
                if character == '/' && next == Some('*') {
                    chunks.push(blank_chars(&chars, keep_start, index));
                    chunks.push("  ".to_owned());
                    keep_start = index + 2;
                    depth += 1;
                    index += 2;
                } else if character == '*' && next == Some('/') {
                    chunks.push(blank_chars(&chars, keep_start, index));
                    chunks.push("  ".to_owned());
                    keep_start = index + 2;
                    depth -= 1;
                    index += 2;
                    if depth == 0 {
                        mode = StripMode::Code;
                    }
                } else {
                    index += 1;
                }
            }
            StripMode::LineString => {
                let character = chars[index];
                if character == '\\' {
                    index += if index + 1 < len { 2 } else { 1 };
                    continue;
                }
                if character == '"' || character == '\n' || character == '\r' {
                    mode = StripMode::Code;
                }
                index += 1;
            }
            StripMode::MultiString => {
                let character = chars[index];
                if character == '\\' {
                    index += if index + 1 < len { 2 } else { 1 };
                } else if character == '"'
                    && chars.get(index + 1) == Some(&'"')
                    && chars.get(index + 2) == Some(&'"')
                {
                    mode = StripMode::Code;
                    index += 3;
                } else {
                    index += 1;
                }
            }
        }
    }
    if matches!(mode, StripMode::Block) {
        chunks.push(blank_chars(&chars, keep_start, len));
    } else if len > keep_start {
        chunks.push(chars[keep_start..len].iter().collect());
    }
    chunks.concat()
}

enum MaskMode {
    Code,
    LineComment,
    LineString,
    MultiString,
}

pub fn blank_strings_and_line_comments(contents: &str) -> String {
    let chars: Vec<char> = contents.chars().collect();
    let len = chars.len();
    let mut chunks: Vec<String> = Vec::new();
    let mut index = 0usize;
    let mut keep_start = 0usize;
    let mut mode = MaskMode::Code;

    let flush_keep = |chunks: &mut Vec<String>, keep_start: &mut usize, until: usize| {
        if until > *keep_start {
            chunks.push(chars[*keep_start..until].iter().collect());
        }
        *keep_start = until;
    };
    let blank_pending = |chunks: &mut Vec<String>, keep_start: &mut usize, until: usize| {
        chunks.push(blank_chars(&chars, *keep_start, until));
        *keep_start = until;
    };

    while index < len {
        match mode {
            MaskMode::Code => {
                let character = chars[index];
                let next = chars.get(index + 1).copied();
                let next2 = chars.get(index + 2).copied();
                if character == '/' && next == Some('/') {
                    flush_keep(&mut chunks, &mut keep_start, index);
                    mode = MaskMode::LineComment;
                    index += 2;
                } else if character == '"' && next == Some('"') && next2 == Some('"') {
                    flush_keep(&mut chunks, &mut keep_start, index + 3);
                    mode = MaskMode::MultiString;
                    index += 3;
                } else if character == '"' {
                    flush_keep(&mut chunks, &mut keep_start, index + 1);
                    mode = MaskMode::LineString;
                    index += 1;
                } else {
                    index += 1;
                }
            }
            MaskMode::LineComment => {
                let character = chars[index];
                if character == '\n' || character == '\r' {
                    blank_pending(&mut chunks, &mut keep_start, index);
                    mode = MaskMode::Code;
                }
                index += 1;
            }
            MaskMode::LineString => {
                let character = chars[index];
                if character == '\\' {
                    index += if index + 1 < len { 2 } else { 1 };
                    continue;
                }
                if character == '"' || character == '\n' || character == '\r' {
                    blank_pending(&mut chunks, &mut keep_start, index);
                    mode = MaskMode::Code;
                }
                index += 1;
            }
            MaskMode::MultiString => {
                let character = chars[index];
                if character == '\\' {
                    index += if index + 1 < len { 2 } else { 1 };
                } else if character == '"'
                    && chars.get(index + 1) == Some(&'"')
                    && chars.get(index + 2) == Some(&'"')
                {
                    blank_pending(&mut chunks, &mut keep_start, index);
                    mode = MaskMode::Code;
                    index += 3;
                } else {
                    index += 1;
                }
            }
        }
    }
    if matches!(mode, MaskMode::Code) {
        flush_keep(&mut chunks, &mut keep_start, len);
    } else {
        chunks.push(blank_chars(&chars, keep_start, len));
    }
    chunks.concat()
}

fn string_literal(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() < 2 || chars[0] != '"' || chars[chars.len() - 1] != '"' {
        return None;
    }
    let body: String = chars[1..chars.len() - 1].iter().collect();
    if body.is_empty() || body.contains("\\(") || body.contains("${") {
        return None;
    }
    let body_chars: Vec<char> = body.chars().collect();
    let mut value = String::new();
    let mut index = 0usize;
    while index < body_chars.len() {
        let character = body_chars[index];
        if character == '\\' {
            let next = body_chars.get(index + 1)?;
            value.push(*next);
            index += 2;
            continue;
        }
        value.push(character);
        index += 1;
    }
    if value.is_empty() { None } else { Some(value) }
}

fn closing_quote(code: &[u16], open: usize) -> isize {
    let mut index = open + 1;
    while index < code.len() {
        if code[index] == b'\\' as u16 {
            index += 2;
            continue;
        }
        if code[index] == b'"' as u16 {
            return index as isize;
        }
        index += 1;
    }
    -1
}

fn closing_parenthesis(code: &[u16], open: usize) -> isize {
    let mut depth = 0isize;
    let mut index = open;
    while index < code.len() {
        let character = code[index];
        if character == b'"' as u16 {
            let closed = closing_quote(code, index);
            if closed < 0 {
                return -1;
            }
            index = closed as usize;
        } else if character == b'(' as u16 {
            depth += 1;
        } else if character == b')' as u16 {
            depth -= 1;
            if depth == 0 {
                return index as isize;
            }
        }
        index += 1;
    }
    -1
}

fn package_declaration(body: &str, line: f64) -> Option<Value> {
    let url_match = URL_FIELD.captures(body);
    let from_match = FROM_FIELD.captures(body);
    let exact_match = EXACT_FIELD.captures(body);
    let url_match = url_match?;
    if from_match.is_some() == exact_match.is_some() {
        return None;
    }
    let url = string_literal(url_match.get(1).map(|m| m.as_str()));
    let value = string_literal(
        from_match
            .as_ref()
            .or(exact_match.as_ref())
            .and_then(|found| found.get(1))
            .map(|m| m.as_str()),
    );
    let (url, value) = (url?, value?);
    Some(json!({
        "kind": "package",
        "url": url,
        "requirement": if from_match.is_some() { "from" } else { "exact" },
        "value": value,
        "line": line,
    }))
}

fn package_from_call(code: &[u16], open: usize, line: f64) -> Option<(Option<Value>, usize)> {
    let end = closing_parenthesis(code, open);
    if end < 0 {
        return None;
    }
    let end = end as usize;
    let body = String::from_utf16_lossy(&code[open + 1..end]);
    if DYNAMIC_BODY.is_match(&body) || PATH_LIKE.is_match(&body) || RANGE_LIKE.is_match(&body) {
        return Some((None, end));
    }
    Some((package_declaration(&body, line), end))
}

fn utf16_to_byte(text: &str, units: usize) -> usize {
    let mut count = 0usize;
    for (byte, character) in text.char_indices() {
        if count >= units {
            return byte;
        }
        count += character.len_utf16();
    }
    text.len()
}

fn packages_on_line(code: &str, masked: &str, line: f64) -> Vec<Value> {
    let code_units: Vec<u16> = code.encode_utf16().collect();
    let masked_units: Vec<u16> = masked.encode_utf16().collect();
    let mut declarations = Vec::new();
    let mut search_from = 0usize;
    while search_from < masked_units.len() {
        let byte_start = utf16_to_byte(masked, search_from);
        let found = PACKAGE_CALL.find(&masked[byte_start..]);
        let Some(found) = found else {
            break;
        };
        let relative = masked[byte_start..byte_start + found.start()]
            .encode_utf16()
            .count();
        let start = search_from + relative;
        let Some(open) =
            (start..masked_units.len()).find(|&index| masked_units[index] == b'(' as u16)
        else {
            break;
        };
        let Some((declaration, end)) = package_from_call(&code_units, open, line) else {
            break;
        };
        if let Some(declaration) = declaration {
            declarations.push(declaration);
        }
        search_from = end + 1;
    }
    declarations
}

fn split_lines(contents: &str) -> Vec<String> {
    split_crlf_lines(contents)
}

pub fn parse_package_swift(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let without_bom = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let without_blocks = strip_block_comments(without_bom);
    let masked = blank_strings_and_line_comments(&without_blocks);
    let mut declarations = Vec::new();
    let code_lines = split_lines(&without_blocks);
    let mask_lines = split_lines(&masked);
    for (index, raw_line) in code_lines.iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let line = (index + 1) as f64;
        let mask_line = mask_lines.get(index).map(String::as_str).unwrap_or("");
        if index == 0
            && let Some(tools) = TOOLS_VERSION.captures(raw_line)
            && let Some(value) = tools.get(1)
            && !value.as_str().is_empty()
        {
            declarations
                .push(json!({"kind": "tools-version", "value": value.as_str(), "line": 1.0}));
        }
        if !PACKAGE_CALL.is_match(mask_line) {
            continue;
        }
        declarations.extend(packages_on_line(raw_line, mask_line, line));
    }
    Ok(declarations)
}

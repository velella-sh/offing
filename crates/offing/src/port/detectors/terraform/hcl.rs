//! Port of `src/detectors/terraform/hcl.ts`.

use regex::Regex;
use std::sync::LazyLock;

use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DECLARATIONS: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HclSource {
    pub source: String,
    /// Masked like the TypeScript oracle (UTF-16 code units per non-newline character).
    pub masked: String,
    /// Byte-aligned masked text used for Rust source slicing; same byte length as `source`.
    pub(crate) aligned_masked: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HclBlock {
    pub name: String,
    pub header: String,
    pub body_start: usize,
    pub body_end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HclAttributeValue {
    pub name: String,
    pub value: String,
    pub literal: bool,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringAttribute {
    pub name: String,
    pub value: String,
    pub line: usize,
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn blank(text: &str, utf16: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\n' {
            out.push('\n');
        } else {
            let count = if utf16 {
                character.len_utf16()
            } else {
                character.len_utf8()
            };
            for _ in 0..count {
                out.push(' ');
            }
        }
    }
    out
}

fn safe_slice(text: &str, start: usize, length: usize) -> &str {
    let end = (start + length).min(text.len());
    let mut start = start.min(text.len());
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let mut end = end.max(start);
    while end > start && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[start..end]
}

fn safe_slice_to(text: &str, start: usize, end: usize) -> &str {
    let mut start = start.min(text.len());
    let mut end = end.min(text.len());
    while start < end && !text.is_char_boundary(start) {
        start += 1;
    }
    while end > start && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[start..end]
}

static HEREDOC_OPENER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^<<-?([A-Za-z_][A-Za-z0-9_]*)").expect("heredoc regex"));
static ATTRIBUTE_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z_][A-Za-z0-9_-]*)[^\S\n]*=").expect("attribute start regex")
});
static ATTRIBUTE_QUOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^([A-Za-z_][A-Za-z0-9_-]*)[^\S\n]*=[^\S\n]*""#).expect("attribute quote regex")
});
static BLOCK_OPENER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^([A-Za-z_][A-Za-z0-9_-]*)([^\S\n]*(?:"[^"\n]*"[^\S\n]*)*(?:=[^\S\n]*)?)\{"#)
        .expect("block opener regex")
});

/// True when a heredoc opener (`<<MARKER` or `<<-MARKER`) starts at `index`.
pub fn is_heredoc_start(text: &str, index: usize) -> bool {
    let slice = safe_slice(text, index, 4);
    slice.starts_with("<<")
        && slice[2..].chars().next().is_some_and(|character| {
            let rest = if character == '-' {
                &slice[3..]
            } else {
                &slice[2..]
            };
            rest.chars()
                .next()
                .is_some_and(|next| next.is_ascii_alphabetic() || next == '_')
        })
}

/// Offset just after the closing line of the heredoc whose opener starts at `index`.
pub fn heredoc_end(text: &str, index: usize) -> Option<usize> {
    if !is_heredoc_start(text, index) {
        return None;
    }
    let rest = text.get(index..)?;
    let opener = HEREDOC_OPENER.captures(rest)?;
    let marker = opener.get(1)?.as_str();
    let tail = &rest[opener.get(0)?.end()..];
    let mut cursor = 0usize;
    while let Some(relative) = tail[cursor..].find('\n') {
        let newline = cursor + relative;
        let after = newline + 1;
        let mut position = after;
        let bytes = tail.as_bytes();
        while position < bytes.len() && (bytes[position] == b'\t' || bytes[position] == b' ') {
            position += 1;
        }
        if tail[position..].starts_with(marker) {
            let mut end = position + marker.len();
            let tail_bytes = tail.as_bytes();
            while end < tail_bytes.len() && (tail_bytes[end] == b'\t' || tail_bytes[end] == b' ') {
                end += 1;
            }
            if end == tail_bytes.len() {
                return Some(index + opener.get(0)?.end() + end);
            }
            if tail[end..].starts_with("\r\n") {
                return Some(index + opener.get(0)?.end() + end + 2);
            }
            if tail[end..].starts_with('\n') {
                return Some(index + opener.get(0)?.end() + end + 1);
            }
        }
        cursor = after;
    }
    None
}

fn mask_block_comment(source: &str, index: usize, utf16: bool) -> Option<(String, usize)> {
    let end = source.get(index + 2..)?.find("*/")? + index + 2;
    Some((blank(&source[index..end + 2], utf16), end + 2))
}

fn mask_line_comment(source: &str, index: usize, utf16: bool) -> (String, usize) {
    let end = source[index..].find('\n').map(|offset| index + offset);
    let stop = end.unwrap_or(source.len());
    (blank(&source[index..stop], utf16), stop)
}

fn mask_heredoc(source: &str, index: usize, utf16: bool) -> Option<(String, usize)> {
    let end = heredoc_end(source, index)?;
    Some((blank(&source[index..end], utf16), end))
}

fn mask_string(source: &str, index: usize, utf16: bool) -> Option<(String, usize)> {
    let bytes = source.as_bytes();
    let mut position = index + 1;
    loop {
        if position >= bytes.len() || bytes[position] == b'\n' {
            return None;
        }
        if bytes[position] == b'\\' {
            position += 2;
        } else if bytes[position] == b'"' {
            break;
        } else {
            position += 1;
        }
    }
    let contents = safe_slice_to(source, index + 1, position);
    Some((format!("\"{}\"", blank(contents, utf16)), position + 1))
}

fn mask_step(source: &str, index: usize, utf16: bool) -> Option<(String, usize)> {
    let character = source.get(index..)?.chars().next()?;
    if source.get(index..)?.starts_with("/*") {
        return mask_block_comment(source, index, utf16);
    }
    if character == '#' || source.get(index..)?.starts_with("//") {
        return Some(mask_line_comment(source, index, utf16));
    }
    if is_heredoc_start(source, index) {
        return mask_heredoc(source, index, utf16);
    }
    if character == '"' {
        return mask_string(source, index, utf16);
    }
    Some((character.to_string(), index + character.len_utf8()))
}

/// Blank comments, string contents, and heredocs.
fn mask_hcl(source: &str, utf16: bool) -> Option<String> {
    let mut chunks = String::new();
    let mut index = 0usize;
    while index < source.len() {
        let (text, next) = mask_step(source, index, utf16)?;
        chunks.push_str(&text);
        index = next;
    }
    Some(chunks)
}

/// Bound and mask a file. Returns undefined for oversized or unterminated input.
pub fn prepare_hcl(contents: &str) -> Option<HclSource> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return None;
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let source = normalized
        .split('\n')
        .map(|line| {
            if utf16_len(line) > MAXIMUM_LINE_LENGTH {
                " ".repeat(utf16_len(line))
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let masked = mask_hcl(&source, true)?;
    let aligned_masked = mask_hcl(&source, false)?;
    Some(HclSource {
        source,
        masked,
        aligned_masked,
    })
}

/// The 1-based line of a byte offset.
pub fn line_at(text: &str, offset: usize) -> usize {
    let mut line = 1usize;
    let end = offset.min(text.len());
    for (index, byte) in text.bytes().enumerate() {
        if index >= end {
            break;
        }
        if byte == b'\n' {
            line += 1;
        }
    }
    line
}

/// Offset of the matching `}` for the `{` at `open_brace`.
pub fn closing_brace(masked: &str, open_brace: usize) -> Option<usize> {
    let bytes = masked.as_bytes();
    let mut depth = 1i64;
    let mut index = open_brace.saturating_add(1);
    while index < bytes.len() {
        if bytes[index] == b'{' {
            depth += 1;
        } else if bytes[index] == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

fn at_line_start(masked: &str, index: usize, start: usize) -> bool {
    let bytes = masked.as_bytes();
    let mut position = index;
    while position > start {
        position -= 1;
        let character = bytes[position];
        if character == b'\n' || character == b'{' {
            return true;
        }
        if character != b' ' && character != b'\t' {
            return false;
        }
    }
    true
}

fn next_char_len(text: &str, index: usize) -> usize {
    text.get(index..)
        .and_then(|rest| rest.chars().next())
        .map(char::len_utf8)
        .unwrap_or(1)
}

/// Blocks opened at depth 0 of `[start, end)`: `name {`, `name "label" {`, and `name = {`.
pub fn direct_blocks(hcl: &HclSource, start: usize, end: usize) -> Vec<HclBlock> {
    let mut found = Vec::new();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let Some(rest) = hcl.aligned_masked.get(index..) else {
            break;
        };
        let character = rest.chars().next().unwrap_or('\0');
        if character == '{' || character == '[' || character == '(' {
            depth += 1;
            index += 1;
            continue;
        } else if character == '}' || character == ']' || character == ')' {
            depth -= 1;
            index += 1;
            continue;
        }
        if depth == 0
            && (character.is_ascii_alphabetic() || character == '_')
            && at_line_start(&hcl.aligned_masked, index, start)
            && let Some(captures) =
                BLOCK_OPENER.captures(safe_slice(&hcl.aligned_masked, index, MAXIMUM_LINE_LENGTH))
        {
            let matched = captures.get(0).map(|group| group.end()).unwrap_or(0);
            let open_brace = index + matched - 1;
            if open_brace < end {
                let close = closing_brace(&hcl.aligned_masked, open_brace);
                if let Some(close) = close
                    && close <= end
                {
                    let name = captures
                        .get(1)
                        .map(|group| group.as_str().to_owned())
                        .unwrap_or_default();
                    let header =
                        safe_slice_to(&hcl.source, index + name.len(), open_brace).to_owned();
                    found.push(HclBlock {
                        name,
                        header,
                        body_start: open_brace + 1,
                        body_end: close,
                    });
                    index = close + 1;
                    continue;
                }
            }
        }
        index += next_char_len(&hcl.aligned_masked, index);
    }
    found
}

/// Plain `name = "literal"` attributes at depth 0 of `[start, end)`.
pub fn string_attributes(hcl: &HclSource, start: usize, end: usize) -> Vec<StringAttribute> {
    let mut found = Vec::new();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let Some(rest) = hcl.aligned_masked.get(index..) else {
            break;
        };
        let character = rest.chars().next().unwrap_or('\0');
        if character == '{' || character == '[' || character == '(' {
            depth += 1;
            index += 1;
            continue;
        } else if character == '}' || character == ']' || character == ')' {
            depth -= 1;
            index += 1;
            continue;
        }
        if depth == 0
            && (character.is_ascii_alphabetic() || character == '_')
            && at_line_start(&hcl.aligned_masked, index, start)
            && let Some(captures) = ATTRIBUTE_QUOTE.captures(safe_slice(
                &hcl.aligned_masked,
                index,
                MAXIMUM_LINE_LENGTH,
            ))
        {
            let matched = captures.get(0).map(|group| group.end()).unwrap_or(0);
            let open = index + matched - 1;
            if let Some(close_relative) = hcl
                .aligned_masked
                .get(open + 1..end)
                .and_then(|text| text.find('"'))
            {
                let close = open + 1 + close_relative;
                let line_end = hcl
                    .aligned_masked
                    .get(close + 1..)
                    .and_then(|rest| rest.find('\n'))
                    .map(|offset| close + 1 + offset)
                    .filter(|line_end| *line_end <= end);
                let rest_end = line_end.unwrap_or(end);
                let rest = safe_slice_to(&hcl.aligned_masked, close + 1, rest_end);
                let trimmed = js_trim(rest);
                if trimmed.is_empty() || trimmed.starts_with('}') {
                    let value = safe_slice_to(&hcl.source, open + 1, close);
                    if !value.is_empty()
                        && !value.contains('\\')
                        && !value.contains("${")
                        && !value.contains("%{")
                        && value == js_trim(value)
                    {
                        found.push(StringAttribute {
                            name: captures
                                .get(1)
                                .map(|group| group.as_str().to_owned())
                                .unwrap_or_default(),
                            value: value.to_owned(),
                            line: line_at(&hcl.source, open + 1),
                        });
                        index = close + 1;
                        continue;
                    }
                }
            }
        }
        index += next_char_len(&hcl.aligned_masked, index);
    }
    found
}

fn is_plain_literal(value: &str) -> bool {
    !value.is_empty()
        && value == js_trim(value)
        && !value.contains("${")
        && !value.contains("%{")
        && !value.contains('\\')
}

fn quoted_attribute(
    hcl: &HclSource,
    name: String,
    equals: usize,
    stop: usize,
) -> Option<(HclAttributeValue, usize)> {
    let open = hcl.aligned_masked.get(equals..)?.find('"')? + equals;
    let close = hcl.aligned_masked.get(open + 1..)?.find('"')? + open + 1;
    if close >= stop {
        return None;
    }
    let rest = js_trim(safe_slice_to(&hcl.aligned_masked, close + 1, stop));
    if !rest.is_empty() && !rest.starts_with('}') {
        return None;
    }
    let value = safe_slice_to(&hcl.source, open + 1, close);
    let literal = is_plain_literal(value);
    Some((
        HclAttributeValue {
            name,
            value: if literal {
                value.to_owned()
            } else {
                safe_slice_to(&hcl.source, open, close + 1).to_owned()
            },
            literal,
            line: line_at(&hcl.source, open + 1),
        },
        close + 1,
    ))
}

/// Every `name = <value>` attribute at depth 0 of `[start, end)`.
pub fn attribute_values(hcl: &HclSource, start: usize, end: usize) -> Vec<HclAttributeValue> {
    let mut found = Vec::new();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let Some(rest) = hcl.aligned_masked.get(index..) else {
            break;
        };
        let character = rest.chars().next().unwrap_or('\0');
        if character == '{' || character == '[' || character == '(' {
            depth += 1;
            index += 1;
            continue;
        } else if character == '}' || character == ']' || character == ')' {
            depth -= 1;
            index += 1;
            continue;
        }
        if depth == 0
            && (character.is_ascii_alphabetic() || character == '_')
            && at_line_start(&hcl.aligned_masked, index, start)
            && let Some(captures) = ATTRIBUTE_START.captures(safe_slice(
                &hcl.aligned_masked,
                index,
                MAXIMUM_LINE_LENGTH,
            ))
        {
            let matched = captures.get(0).map(|group| group.end()).unwrap_or(0);
            let name = captures
                .get(1)
                .map(|group| group.as_str().to_owned())
                .unwrap_or_default();
            let equals = index + matched - 1;
            let line_end = hcl
                .aligned_masked
                .get(equals..)
                .and_then(|text| text.find('\n'))
                .map(|offset| equals + offset);
            let stop = match line_end {
                Some(line_end) if line_end <= end => line_end,
                _ => end,
            };
            let masked_value = js_trim(safe_slice_to(&hcl.aligned_masked, equals + 1, stop));
            if masked_value.is_empty() {
                index += next_char_len(&hcl.aligned_masked, index);
                continue;
            }
            if masked_value.starts_with('"') {
                if let Some((value, next)) = quoted_attribute(hcl, name, equals, stop) {
                    found.push(value);
                    index = next;
                    continue;
                }
            } else {
                found.push(HclAttributeValue {
                    name,
                    value: masked_value.to_owned(),
                    literal: false,
                    line: line_at(&hcl.source, equals + 1),
                });
                index = equals + 1;
                continue;
            }
        }
        index += next_char_len(&hcl.aligned_masked, index);
    }
    found
}

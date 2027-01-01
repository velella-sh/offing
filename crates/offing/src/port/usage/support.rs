//! Package-local helpers for the Source Usage port: JavaScript string units and regexes.

use fancy_regex::Regex;

use crate::port::required::{CoreResult, JsError};

/// Number of UTF-16 code units in `text`, matching JavaScript's `String.length`.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// UTF-16 offset of a byte offset in `text`, matching JavaScript string indices.
pub fn utf16_index(text: &str, byte_offset: usize) -> usize {
    let end = byte_offset.min(text.len());
    let end = (0..=end)
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0);
    text[..end].encode_utf16().count()
}

/// Converts a UTF-16 offset to a byte offset in `text`, clamped to the end.
pub fn byte_index(text: &str, utf16_offset: usize) -> usize {
    let mut units = 0usize;
    for (byte, character) in text.char_indices() {
        if units >= utf16_offset {
            return byte;
        }
        units += character.len_utf16();
    }
    text.len()
}

/// JavaScript `String.prototype.split(/\r?\n/)`.
pub fn split_lines(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(source[start..end].to_owned());
            index += 1;
            start = index;
        } else {
            index += 1;
        }
    }
    lines.push(source[start..].to_owned());
    lines
}

/// Compiles a JavaScript-style regular expression with the crate's backtracking engine.
pub fn regex(pattern: &str) -> CoreResult<Regex> {
    Regex::new(pattern).map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))
}

/// JavaScript `String.prototype.trim` for the whitespace classes the runtime recognizes.
pub fn trim(text: &str) -> &str {
    crate::port::required::js_trim(text)
}

/// JavaScript's default `<` string ordering, which compares UTF-16 code units.
pub fn js_string_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// JavaScript `line.indexOf(needle, from)` returning a UTF-16 column (one-based) when found.
pub fn find_utf16(text: &str, needle: &str, from_byte: usize) -> Option<usize> {
    let from = from_byte.min(text.len());
    let from = (0..=from)
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0);
    text[from..].find(needle).map(|found| {
        let byte = from + found;
        utf16_index(text, byte) + 1
    })
}

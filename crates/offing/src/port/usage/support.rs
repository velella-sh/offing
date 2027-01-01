//! Package-local helpers for the Source Usage port: JavaScript string units and regexes.

use std::collections::{HashMap, VecDeque};
use std::sync::{LazyLock, Mutex};

use fancy_regex::Regex;

use crate::port::required::{CoreResult, JsError};

/// ECMAScript `\s` character class: WhiteSpace plus LineTerminator, including U+FEFF.
pub const JS_WHITESPACE_CLASS_BODY: &str = r"\u{9}\u{a}\u{b}\u{c}\u{d}\u{20}\u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

/// ECMAScript whitespace predicate for manual scans that mirror `\s`.
pub fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{9}'..='\u{d}'
            | '\u{20}'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// Rewrites ECMAScript `\s`/`\S` classes to their exact character sets for Rust regexes.
pub fn js_regex_source(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut output = String::with_capacity(pattern.len() + 32);
    let mut index = 0usize;
    let mut in_class = false;
    while index < chars.len() {
        let character = chars[index];
        if character == '\\' {
            let Some(&next) = chars.get(index + 1) else {
                output.push(character);
                break;
            };
            match next {
                's' => {
                    if in_class {
                        output.push_str(JS_WHITESPACE_CLASS_BODY);
                    } else {
                        output.push('[');
                        output.push_str(JS_WHITESPACE_CLASS_BODY);
                        output.push(']');
                    }
                }
                'S' if !in_class => {
                    output.push_str("[^");
                    output.push_str(JS_WHITESPACE_CLASS_BODY);
                    output.push(']');
                }
                _ => {
                    output.push('\\');
                    output.push(next);
                }
            }
            index += 2;
            continue;
        }
        if character == '[' && !in_class {
            in_class = true;
        } else if character == ']' && in_class {
            in_class = false;
        }
        output.push(character);
        index += 1;
    }
    output
}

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

const REGEX_CACHE_LIMIT: usize = 512;

#[derive(Default)]
struct RegexCache {
    entries: HashMap<String, Regex>,
    order: VecDeque<String>,
}

impl RegexCache {
    fn get(&mut self, pattern: &str) -> Option<Regex> {
        let compiled = self.entries.get(pattern).cloned()?;
        if let Some(position) = self.order.iter().position(|key| key == pattern) {
            self.order.remove(position);
        }
        self.order.push_back(pattern.to_owned());
        Some(compiled)
    }

    fn insert(&mut self, pattern: String, compiled: Regex) {
        if !self.entries.contains_key(&pattern) {
            while self.entries.len() >= REGEX_CACHE_LIMIT {
                let Some(oldest) = self.order.pop_front() else {
                    break;
                };
                self.entries.remove(&oldest);
            }
            self.order.push_back(pattern.clone());
        }
        self.entries.insert(pattern, compiled);
    }
}

static REGEX_CACHE: LazyLock<Mutex<RegexCache>> =
    LazyLock::new(|| Mutex::new(RegexCache::default()));

/// Compiles a JavaScript-style regular expression, memoizing a bounded LRU set of patterns.
pub fn regex(pattern: &str) -> CoreResult<Regex> {
    if let Some(compiled) = REGEX_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(pattern)
    {
        return Ok(compiled);
    }
    let source = js_regex_source(pattern);
    let compiled = Regex::new(&source)
        .map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))?;
    REGEX_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(pattern.to_owned(), compiled.clone());
    Ok(compiled)
}

/// JavaScript `String.prototype.trim` for the whitespace classes the runtime recognizes.
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_whitespace_includes_bom_and_excludes_nel() {
        assert!(is_js_whitespace('\u{feff}'));
        assert!(is_js_whitespace('\u{2003}'));
        assert!(!is_js_whitespace('\u{85}'));
        let pattern = regex(r"^\s*import\s+(\S+)$").unwrap();
        assert_eq!(
            pattern
                .captures("\u{feff}import foo")
                .unwrap()
                .unwrap()
                .get(1)
                .unwrap()
                .as_str(),
            "foo"
        );
        let class = regex(r"[\s,]+").unwrap();
        assert!(class.is_match("\u{feff},").unwrap());
        assert_eq!(trim("\u{feff} x \u{feff}"), "x");
        assert_eq!(trim("\u{85} x \u{85}"), "\u{85} x \u{85}");
        assert_eq!(trim("\u{feff}\u{85}x"), "\u{85}x");
    }

    #[test]
    fn regex_cache_is_bounded() {
        for index in 0..(REGEX_CACHE_LIMIT + 20) {
            regex(&format!("^bounded{index}$")).unwrap();
        }
        let cache = REGEX_CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert!(cache.entries.len() <= REGEX_CACHE_LIMIT);
        assert_eq!(cache.order.len(), cache.entries.len());
    }
}

//! Port of `src/version-files/tool-versions.ts`.

use crate::port::required::{CoreResult, js_trim};
use serde_json::{Map, Value};

fn is_js_whitespace(character: char) -> bool {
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

fn split_js_whitespace(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    if line.is_empty() {
        parts.push("");
        return parts;
    }
    let mut start = 0usize;
    let mut chars = line.char_indices().peekable();
    while let Some((index, character)) = chars.next() {
        if is_js_whitespace(character) {
            parts.push(&line[start..index]);
            while let Some(&(_, next)) = chars.peek() {
                if is_js_whitespace(next) {
                    chars.next();
                } else {
                    break;
                }
            }
            start = match chars.peek() {
                Some(&(next_index, _)) => next_index,
                None => line.len(),
            };
        }
    }
    if start == line.len() {
        parts.push("");
    } else {
        parts.push(&line[start..]);
    }
    parts
}

fn strip_comments(text: &str, spaced_comments: bool) -> &str {
    if !spaced_comments {
        return match text.find('#') {
            Some(index) => &text[..index],
            None => text,
        };
    }
    let mut previous: Option<char> = None;
    for (index, character) in text.char_indices() {
        if character == '#' && previous.is_some_and(is_js_whitespace) {
            return &text[..index];
        }
        previous = Some(character);
    }
    text
}

fn extract_tail(text: &str) -> String {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut index = 0usize;
    while index < chars.len() && !is_js_whitespace(chars[index].1) {
        index += 1;
    }
    if index == 0 || index >= chars.len() {
        return String::new();
    }
    let whitespace_start = index;
    while index < chars.len() && is_js_whitespace(chars[index].1) {
        index += 1;
    }
    if index == whitespace_start || index >= chars.len() {
        return String::new();
    }
    let rest = &text[chars[index].0..];
    if rest
        .chars()
        .any(|character| matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
    {
        return String::new();
    }
    rest.to_owned()
}

fn option_number(options: Option<&Value>, key: &str) -> Option<f64> {
    options
        .and_then(|options| options.get(key))
        .and_then(Value::as_f64)
}

fn option_bool(options: Option<&Value>, key: &str) -> bool {
    options
        .and_then(|options| options.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// ```typescript
/// parseToolVersionEntries(contents: string, options: ToolVersionsOptions = {}): ToolVersionEntry[]
/// ```
pub fn parse_tool_version_entries(
    contents: &str,
    options: Option<&Value>,
) -> CoreResult<Vec<Value>> {
    let max_bytes = option_number(options, "maxBytes");
    let max_line = option_number(options, "maxLine");
    let legacy_newlines = option_bool(options, "legacyNewlines");
    let trim_before_limit = option_bool(options, "trimBeforeLimit");
    let spaced_comments = option_bool(options, "spacedComments");

    if let Some(max_bytes) = max_bytes
        && contents.len() as f64 > max_bytes
    {
        return Ok(Vec::new());
    }

    let lines = if legacy_newlines {
        split_legacy_newlines(contents)
    } else {
        split_crlf_lf(contents)
    };
    let mut entries = Vec::new();
    for (index, raw) in lines.into_iter().enumerate() {
        let text = js_trim(raw);
        let limited = if trim_before_limit { text } else { raw };
        if let Some(max_line) = max_line
            && limited.encode_utf16().count() as f64 > max_line
        {
            continue;
        }
        if text.starts_with('#') {
            continue;
        }
        let cleaned = js_trim(strip_comments(text, spaced_comments));
        let parts = split_js_whitespace(cleaned);
        let tool = parts.first().copied().unwrap_or("");
        if tool.is_empty() {
            continue;
        }
        let versions: Vec<Value> = parts
            .iter()
            .skip(1)
            .map(|version| Value::String((*version).to_owned()))
            .collect();
        let tail = extract_tail(text);
        let mut map = Map::new();
        map.insert("tool".to_owned(), Value::String(tool.to_owned()));
        map.insert("versions".to_owned(), Value::Array(versions));
        map.insert("tail".to_owned(), Value::String(tail));
        map.insert("line".to_owned(), Value::from((index + 1) as u64));
        entries.push(Value::Object(map));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_asdf_entries_and_fallbacks() {
        let contents =
            include_str!("../../../../../tests/fixtures/version-files/asdf/.tool-versions");
        let entries = parse_tool_version_entries(contents, None).unwrap();
        let tools: Vec<(String, u64)> = entries
            .iter()
            .map(|entry| {
                (
                    entry["tool"].as_str().unwrap().to_owned(),
                    entry["line"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            tools,
            vec![
                ("bats".to_owned(), 1),
                ("shellcheck".to_owned(), 2),
                ("shfmt".to_owned(), 3),
                ("golang".to_owned(), 4),
            ]
        );
        assert_eq!(
            parse_tool_version_entries("# comment\r\n\r\n  ruby 3.2.2  3.3.0 # fallback\r\n", None)
                .unwrap(),
            vec![json!({
                "tool": "ruby",
                "versions": ["3.2.2", "3.3.0"],
                "tail": "3.2.2  3.3.0 # fallback",
                "line": 3,
            })]
        );
    }

    #[test]
    fn supports_options_for_limits_and_comments() {
        let spaced = json!({"spacedComments": true});
        assert_eq!(
            parse_tool_version_entries("zlib#x # real\n", Some(&spaced)).unwrap(),
            vec![json!({
                "tool": "zlib#x",
                "versions": [],
                "tail": "# real",
                "line": 1,
            })]
        );
        let limited = json!({"maxLine": 8});
        assert!(
            parse_tool_version_entries("  ruby 3.2  \n", Some(&limited))
                .unwrap()
                .is_empty()
        );
        let limited = json!({"maxLine": 8, "trimBeforeLimit": true});
        assert_eq!(
            parse_tool_version_entries("  ruby 3.2  \n", Some(&limited)).unwrap(),
            vec![json!({
                "tool": "ruby",
                "versions": ["3.2"],
                "tail": "3.2",
                "line": 1,
            })]
        );
        let legacy = json!({"legacyNewlines": true});
        assert_eq!(
            parse_tool_version_entries("ruby 3.2\rnode 18", Some(&legacy))
                .unwrap()
                .len(),
            2
        );
        let bounded = json!({"maxBytes": 3});
        assert!(
            parse_tool_version_entries("ruby 3.2\n", Some(&bounded))
                .unwrap()
                .is_empty()
        );
    }
}

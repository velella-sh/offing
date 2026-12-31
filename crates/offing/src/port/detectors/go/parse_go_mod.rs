//! Port of `src/detectors/go/parse-go-mod.ts`.

use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static GO_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)?$").expect("regex"));
static TOOLCHAIN_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^go[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)?(?:rc[1-9][0-9]*)?$").expect("regex")
});
static MODULE_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^\s(){}$]+$").expect("regex"));
static MODULE_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v[0-9][0-9A-Za-z.+-]*$").expect("regex"));
static DIRECTIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(go|toolchain)\s+(\S+)$").expect("regex"));

fn object_from(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn number_value(number: f64) -> Value {
    if number.is_finite() && number.fract() == 0.0 {
        if number >= 0.0 && number <= u64::MAX as f64 {
            return Value::from(number as u64);
        }
        if number >= i64::MIN as f64 && number <= i64::MAX as f64 {
            return Value::from(number as i64);
        }
    }
    serde_json::Number::from_f64(number)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

pub(crate) fn is_js_whitespace(character: char) -> bool {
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

fn contains_word_ascii(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let word = word.as_bytes();
    if word.is_empty() {
        return true;
    }
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut index = 0usize;
    while index + word.len() <= bytes.len() {
        if &bytes[index..index + word.len()] == word {
            let before_ok = index == 0 || !is_word(bytes[index - 1]);
            let after = index + word.len();
            let after_ok = after == bytes.len() || !is_word(bytes[after]);
            if before_ok && after_ok {
                return true;
            }
        }
        index += 1;
    }
    false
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

fn requirement_value(line: &str, line_number: f64, comment: &str) -> Option<Value> {
    if contains_word_ascii(comment, "indirect") {
        return None;
    }
    let parts = split_js_whitespace(line);
    if parts.len() != 2 {
        return None;
    }
    let module = parts[0];
    let value = parts[1];
    if module.is_empty()
        || value.is_empty()
        || !MODULE_PATH.is_match(module)
        || !MODULE_VERSION.is_match(value)
    {
        return None;
    }
    Some(object_from(vec![
        ("kind", json!("require")),
        ("module", Value::String(module.to_owned())),
        ("value", Value::String(value.to_owned())),
        ("line", number_value(line_number)),
    ]))
}

/// ```typescript
/// requirement(line: string, lineNumber: number, comment: string): GoRequirementDeclaration | undefined
/// ```
pub fn requirement(line: &str, line_number: f64, comment: &str) -> CoreResult<Option<Value>> {
    Ok(requirement_value(line, line_number, comment))
}

pub(crate) fn version_declaration(kind: &str, value: &str, line: f64) -> Option<Value> {
    if kind == "go" && GO_VERSION.is_match(value) {
        return Some(object_from(vec![
            ("kind", json!("go")),
            ("value", Value::String(value.to_owned())),
            ("line", number_value(line)),
        ]));
    }
    if kind == "toolchain" && TOOLCHAIN_VERSION.is_match(value) {
        return Some(object_from(vec![
            ("kind", json!("toolchain")),
            ("value", Value::String(value.to_owned())),
            ("line", number_value(line)),
        ]));
    }
    None
}

/// ```typescript
/// versionDirective(match: RegExpMatchArray, line: number): GoVersionDeclaration | GoToolchainDeclaration | undefined
/// ```
pub fn version_directive(match_value: &Value, line: f64) -> CoreResult<Option<Value>> {
    let kind = match_value.get(1).and_then(Value::as_str);
    let value = match_value.get(2).and_then(Value::as_str);
    let (Some(kind), Some(value)) = (kind, value) else {
        return Ok(None);
    };
    Ok(version_declaration(kind, value, line))
}

struct ModState {
    require_block: bool,
}

fn mod_line_value(code: &str, comment: &str, line: f64, state: &mut ModState) -> Option<Value> {
    if state.require_block {
        if code == ")" {
            state.require_block = false;
            return None;
        }
        return if code.is_empty() {
            None
        } else {
            requirement_value(code, line, comment)
        };
    }

    if code == "require (" {
        state.require_block = true;
        return None;
    }

    if let Some(captures) = DIRECTIVE.captures(code) {
        let kind = captures.get(1).map(|capture| capture.as_str())?;
        let value = captures.get(2).map(|capture| capture.as_str())?;
        return version_declaration(kind, value, line);
    }

    if let Some(rest) = code.strip_prefix("require ") {
        return requirement_value(js_trim(rest), line, comment);
    }
    None
}

/// ```typescript
/// modLine(code: string, comment: string, line: number, state: ModState): GoModDeclaration | undefined
/// ```
pub fn mod_line(code: &str, comment: &str, line: f64, state: &Value) -> CoreResult<Option<Value>> {
    let mut internal = ModState {
        require_block: state
            .get("requireBlock")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    };
    Ok(mod_line_value(code, comment, line, &mut internal))
}

/// ```typescript
/// parseGoMod(contents: string): GoModDeclaration[]
/// ```
pub fn parse_go_mod(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let mut state = ModState {
        require_block: false,
    };
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let (raw_code, comment) = match raw_line.find("//") {
            Some(offset) => (&raw_line[..offset], &raw_line[offset + 2..]),
            None => (raw_line, ""),
        };
        let code = js_trim(raw_code);
        if let Some(declaration) = mod_line_value(code, comment, (index + 1) as f64, &mut state) {
            declarations.push(declaration);
        }
    }
    if state.require_block {
        return Ok(Vec::new());
    }
    Ok(declarations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_positive_fixture() {
        let contents = include_str!("../../../../../../tests/fixtures/go/positive/go.mod.fixture");
        assert_eq!(
            parse_go_mod(contents).unwrap(),
            vec![
                json!({"kind": "go", "value": "1.22.4", "line": 3}),
                json!({"kind": "toolchain", "value": "go1.23.1", "line": 5}),
                json!({"kind": "require", "module": "example.com/direct/single", "value": "v1.2.3", "line": 7}),
                json!({"kind": "require", "module": "example.com/direct/block", "value": "v2.3.4", "line": 10}),
            ]
        );
    }

    #[test]
    fn ignores_comments_indirect_and_dynamic_values() {
        let contents = "module x\nrequire example.com/a v1.0.0 // indirect\ngo latest\n";
        assert!(parse_go_mod(contents).unwrap().is_empty());
        let malformed = "module x\nrequire (\n\texample.com/a v1.0.0\n";
        assert!(parse_go_mod(malformed).unwrap().is_empty());
    }

    #[test]
    fn bounds_bytes_and_line_length_and_handles_crlf() {
        let oversized = "x".repeat(MAXIMUM_INPUT_BYTES + 1);
        assert!(parse_go_mod(&oversized).unwrap().is_empty());
        let long = "x".repeat(MAXIMUM_LINE_LENGTH + 1);
        assert_eq!(
            parse_go_mod(&format!("{long}\ngo 1.22.4\n")).unwrap(),
            vec![json!({"kind": "go", "value": "1.22.4", "line": 2})]
        );
        let contents = "module example.com/test\r\n\r\ngo 1.21.0\r\ntoolchain go1.22.2\r\n";
        assert_eq!(
            parse_go_mod(contents).unwrap(),
            vec![
                json!({"kind": "go", "value": "1.21.0", "line": 3}),
                json!({"kind": "toolchain", "value": "go1.22.2", "line": 4}),
            ]
        );
    }

    #[test]
    fn parses_multiple_requirements_in_block() {
        let contents =
            "require (\n\texample.com/a v1.0.0\n\texample.com/b v2.0.0 // indirect\n\t)\n";
        assert_eq!(
            parse_go_mod(contents).unwrap(),
            vec![
                json!({"kind": "require", "module": "example.com/a", "value": "v1.0.0", "line": 2})
            ]
        );
    }
}

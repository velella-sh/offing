//! Port of `src/detectors/ruby/parse-gemfile.ts`.

use super::parse_ruby_requirement::RUBY_REQUIREMENT;
use super::parse_ruby_runtime::{PINNED_RUBY_VERSION, is_js_whitespace, js_trim};
use serde_json::{Value, json};

pub use super::parse_ruby_runtime::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};

#[derive(Clone, Debug)]
pub struct Token {
    pub value: String,
    pub quoted: bool,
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

pub fn tokenize(line: &str) -> Option<Vec<Token>> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if character == '#' {
            break;
        }
        if character == ',' || is_js_whitespace(character) {
            index += 1;
            continue;
        }
        if character == '"' || character == '\'' {
            let quote = character;
            let mut value = String::new();
            let mut closed = false;
            index += 1;
            while index < chars.len() {
                let next = chars[index];
                if next == '\\' {
                    let escaped = chars.get(index + 1)?;
                    value.push(*escaped);
                    index += 2;
                    continue;
                }
                if next == quote {
                    index += 1;
                    closed = true;
                    break;
                }
                value.push(next);
                index += 1;
            }
            if !closed {
                return None;
            }
            tokens.push(Token {
                value,
                quoted: true,
            });
            continue;
        }
        let start = index;
        while index < chars.len() && !(is_js_whitespace(chars[index]) || chars[index] == ',') {
            index += 1;
        }
        tokens.push(Token {
            value: chars[start..index].iter().collect(),
            quoted: false,
        });
    }
    Some(tokens)
}

fn literal(token: Option<&Token>) -> bool {
    token.is_some_and(|token| {
        token.quoted
            && !token.value.is_empty()
            && !token.value.contains("#{")
            && !token.value.contains("${")
    })
}

fn ruby_directive_value(requirements: &[Token]) -> Option<String> {
    if requirements.len() == 1 {
        let only = &requirements[0];
        if literal(Some(only)) && PINNED_RUBY_VERSION.is_match(&only.value) {
            return Some(only.value.clone());
        }
    }
    if requirements.is_empty() {
        return None;
    }
    let values: Vec<String> = requirements
        .iter()
        .map(|token| {
            if literal(Some(token)) {
                js_trim(&token.value).to_owned()
            } else {
                String::new()
            }
        })
        .collect();
    if values.iter().all(|value| RUBY_REQUIREMENT.is_match(value)) {
        Some(values.join(", "))
    } else {
        None
    }
}

pub fn parse_gemfile(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let Some(tokens) = tokenize(raw_line) else {
            return Vec::new();
        };
        let Some(first) = tokens.first() else {
            continue;
        };
        if first.quoted {
            continue;
        }
        let line = (index + 1) as u64;
        if first.value == "ruby" {
            if let Some(value) = ruby_directive_value(&tokens[1..]) {
                declarations.push(json!({"kind": "ruby", "value": value, "line": line}));
            }
            continue;
        }
        if first.value == "gem" {
            let source = tokens[3.min(tokens.len())..]
                .iter()
                .any(|token| !token.quoted && (token.value == "git:" || token.value == "path:"));
            let second = tokens.get(1);
            let third = tokens.get(2);
            if !source && literal(second) && literal(third) {
                declarations.push(json!({
                    "kind": "gem",
                    "name": second.map(|token| token.value.clone()).unwrap_or_default(),
                    "value": third.map(|token| token.value.clone()).unwrap_or_default(),
                    "line": line,
                }));
            }
        }
    }
    declarations
}

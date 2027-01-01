//! Port of `src/detectors/ruby/parse-gemspec.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

pub use crate::port::detectors::ruby::parse_ruby_runtime::{
    MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH,
};
use crate::port::drift::types::{js_regex, js_trim, js_trim_start, split_crlf_lines};

static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^\s*[A-Za-z_][A-Za-z0-9_]*\.required_ruby_version\s*=\s*(.*)$")
        .expect("gemspec assignment")
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GemspecRubyVersionDeclaration {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiteralAt {
    Value { value: String, rest: String },
    Malformed,
    Undefined,
}

/// Read one quoted literal from the start of `text`.
pub fn literal_at(text: &str) -> LiteralAt {
    let Some(quote) = text
        .chars()
        .next()
        .filter(|character| *character == '"' || *character == '\'')
    else {
        return LiteralAt::Undefined;
    };
    let mut value = String::new();
    let mut chars = text[quote.len_utf8()..].char_indices();
    while let Some((offset, character)) = chars.next() {
        if character == '\\' {
            let Some((_, escaped)) = chars.next() else {
                return LiteralAt::Malformed;
            };
            value.push(escaped);
            continue;
        }
        if character == quote {
            let rest_index = quote.len_utf8() + offset + character.len_utf8();
            return LiteralAt::Value {
                value,
                rest: text[rest_index..].to_owned(),
            };
        }
        value.push(character);
    }
    LiteralAt::Malformed
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssignmentValue {
    Value(String),
    Malformed,
    Undefined,
}

static COMMENT_TAIL: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*(?:#.*)?$").expect("comment tail"));
static WRAPPED_COMMENT_TAIL: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*\)\s*(?:#.*)?$").expect("wrapped comment tail"));

fn is_comment_tail(rest: &str) -> bool {
    COMMENT_TAIL.is_match(rest)
}

fn is_wrapped_comment_tail(rest: &str) -> bool {
    WRAPPED_COMMENT_TAIL.is_match(rest)
}

/// Read a supported required_ruby_version expression, or undefined for an unsupported one.
pub fn assignment_value(rhs: &str) -> AssignmentValue {
    let wrapper = "Gem::Requirement.new(";
    if let Some(after) = rhs.strip_prefix(wrapper) {
        let literal = literal_at(js_trim_start(after));
        return match literal {
            LiteralAt::Malformed => AssignmentValue::Malformed,
            LiteralAt::Undefined => AssignmentValue::Undefined,
            LiteralAt::Value { value, rest } => {
                if !is_wrapped_comment_tail(&rest) || value.is_empty() {
                    AssignmentValue::Undefined
                } else {
                    AssignmentValue::Value(value)
                }
            }
        };
    }
    match literal_at(rhs) {
        LiteralAt::Malformed => AssignmentValue::Malformed,
        LiteralAt::Undefined => AssignmentValue::Undefined,
        LiteralAt::Value { value, rest } => {
            if !is_comment_tail(&rest) || value.is_empty() {
                AssignmentValue::Undefined
            } else {
                AssignmentValue::Value(value)
            }
        }
    }
}

/// Parse supported gemspec declarations without file, network, or process I/O.
pub fn parse_gemspec(contents: &str) -> Vec<GemspecRubyVersionDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    let mut malformed = false;
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let Some(captures) = ASSIGNMENT.captures(raw_line) else {
            continue;
        };
        let rhs = captures
            .get(1)
            .map(|capture| capture.as_str())
            .unwrap_or("");
        match assignment_value(js_trim(rhs)) {
            AssignmentValue::Malformed => malformed = true,
            AssignmentValue::Undefined => {}
            AssignmentValue::Value(value) => {
                if value.contains("#{") || value.contains("${") {
                    continue;
                }
                declarations.push(GemspecRubyVersionDeclaration {
                    value,
                    line: index + 1,
                });
            }
        }
    }
    if malformed { Vec::new() } else { declarations }
}

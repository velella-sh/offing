//! Port of `src/offing-error.ts`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Component, Path, PathBuf};

pub const EXIT_CODES: [(&str, i64); 5] = [
    ("policy", 1),
    ("usage", 2),
    ("data", 3),
    ("parse", 4),
    ("internal", 5),
];

pub const ERROR_CODES: [(&str, &str); 19] = [
    ("policy-failed", "policy"),
    ("invalid-argument", "usage"),
    ("invalid-config", "usage"),
    ("invalid-data-version", "usage"),
    ("unknown-command", "usage"),
    ("scaffold-failed", "usage"),
    ("finding-not-found", "data"),
    ("finding-not-observed", "data"),
    ("data-unavailable", "data"),
    ("data-update-failed", "data"),
    ("package-file-not-found", "data"),
    ("invalid-purl", "parse"),
    ("invalid-version", "parse"),
    ("invalid-date", "parse"),
    ("invalid-agent-file", "parse"),
    ("invalid-sbom", "parse"),
    ("invalid-input", "parse"),
    ("scan-memory-exceeded", "internal"),
    ("internal", "internal"),
];

pub const DEFAULT_REASONS: [(&str, &str); 5] = [
    ("policy", "policy-failed"),
    ("usage", "invalid-argument"),
    ("data", "data-unavailable"),
    ("parse", "invalid-input"),
    ("internal", "internal"),
];

pub const EBB_TO_OFFING_CODES: [(&str, &str); 15] = [
    ("invalid-purl", "invalid-purl"),
    ("invalid-version", "invalid-version"),
    ("invalid-data-version", "invalid-data-version"),
    ("data-unavailable", "data-unavailable"),
    ("data-update-failed", "data-update-failed"),
    ("invalid-date", "invalid-date"),
    ("package-file-not-found", "package-file-not-found"),
    ("rule-not-found", "data-unavailable"),
    ("internal", "internal"),
    ("offline", "data-update-failed"),
    ("no-network", "data-update-failed"),
    ("dns-failure", "data-update-failed"),
    ("proxy-error", "data-update-failed"),
    ("rate-limited", "data-update-failed"),
    ("cache-read-only", "data-update-failed"),
];

/// The error shape shared by the Settings modules. It carries the JavaScript error name, message and code so
/// recordings and callers see the same failure the TypeScript code exposes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortError {
    pub name: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl PortError {
    pub fn offing(code: &str, message: impl Into<String>) -> Self {
        Self {
            name: "OffingError".into(),
            message: message.into(),
            code: Some(code.into()),
        }
    }

    pub fn named(name: &str, code: &str, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            code: Some(code.into()),
        }
    }

    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            name: "Error".into(),
            message: message.into(),
            code: None,
        }
    }

    pub fn kind(&self) -> Option<&'static str> {
        if self.name == "EbbError" {
            return self
                .code
                .as_deref()
                .and_then(ebb_to_offing_code)
                .and_then(failure_class_of);
        }
        self.code.as_deref().and_then(failure_class_of)
    }
}

impl std::fmt::Display for PortError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for PortError {}

pub type PortResult<T> = Result<T, PortError>;

pub fn severity_text(severity: &crate::types::Severity) -> String {
    serde_json::to_value(severity)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub fn error_code_entry(code: &str) -> Option<&'static str> {
    ERROR_CODES
        .iter()
        .find(|(name, _)| *name == code)
        .map(|(_, class)| *class)
}

pub fn failure_class_of(code: &str) -> Option<&'static str> {
    error_code_entry(code)
}

pub fn default_reason(class: &str) -> Option<&'static str> {
    DEFAULT_REASONS
        .iter()
        .find(|(name, _)| *name == class)
        .map(|(_, code)| *code)
}

pub fn exit_code(class: &str) -> Option<i64> {
    EXIT_CODES
        .iter()
        .find(|(name, _)| *name == class)
        .map(|(_, code)| *code)
}

pub fn ebb_to_offing_code(code: &str) -> Option<&'static str> {
    EBB_TO_OFFING_CODES
        .iter()
        .find(|(name, _)| *name == code)
        .map(|(_, target)| *target)
}

pub fn offing_error_new(code: &str, message: &str) -> PortError {
    PortError::offing(code, message)
}

pub fn offing_error_kind(code: &str) -> Option<&'static str> {
    failure_class_of(code)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifiedError {
    pub code: String,
    pub kind: String,
}

/// The reason code and failure class of any error, expressed in Offing's error vocabulary.
pub fn classify_error(error: &PortError) -> ClassifiedError {
    if error.name == "EbbError" {
        let code = error
            .code
            .as_deref()
            .and_then(ebb_to_offing_code)
            .unwrap_or("internal");
        let kind = failure_class_of(code).unwrap_or("internal");
        return ClassifiedError {
            code: code.into(),
            kind: kind.into(),
        };
    }
    if let Some(code) = error.code.as_deref()
        && let Some(kind) = failure_class_of(code)
    {
        return ClassifiedError {
            code: code.into(),
            kind: kind.into(),
        };
    }
    ClassifiedError {
        code: "internal".into(),
        kind: "internal".into(),
    }
}

pub fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number
            .as_f64()
            .is_some_and(|value| value != 0.0 && !value.is_nan()),
        Value::String(value) => !value.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

pub fn node_fs_error(error: &std::io::Error, action: &str, path: &str) -> PortError {
    let (code, description) = match error.kind() {
        std::io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        std::io::ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
        std::io::ErrorKind::AlreadyExists => ("EEXIST", "file already exists"),
        std::io::ErrorKind::InvalidInput => ("EINVAL", "invalid argument"),
        std::io::ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
        std::io::ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
        std::io::ErrorKind::InvalidData => ("EINVAL", "invalid argument"),
        _ => match error.raw_os_error() {
            Some(code) if code == E_LOOP => ("ELOOP", "too many symbolic links encountered"),
            Some(20) => ("ENOTDIR", "not a directory"),
            Some(21) => ("EISDIR", "illegal operation on a directory"),
            Some(code) if code == E_NAMETOOLONG => ("ENAMETOOLONG", "file name too long"),
            Some(24) => ("EMFILE", "too many open files"),
            Some(23) => ("ENFILE", "too many open files in system"),
            _ => ("EIO", "i/o error"),
        },
    };
    let message = if code == "EISDIR" && action == "read" {
        format!("{code}: {description}, {action}")
    } else {
        format!("{code}: {description}, {action} '{path}'")
    };
    PortError {
        name: "Error".into(),
        message,
        code: Some(code.into()),
    }
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
const E_LOOP: i32 = 62;
#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "freebsd")))]
const E_LOOP: i32 = 40;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
const E_NAMETOOLONG: i32 = 63;
#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "freebsd")))]
const E_NAMETOOLONG: i32 = 36;

/// ECMAScript whitespace: Unicode space separators plus the extra line and BOM characters.
pub fn js_is_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(js_is_whitespace)
}

pub fn js_trim_start(text: &str) -> &str {
    text.trim_start_matches(js_is_whitespace)
}

pub fn js_trim_end(text: &str) -> &str {
    text.trim_end_matches(js_is_whitespace)
}

pub fn js_number_value(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
        if value < 0.0 {
            Value::from(value as i64)
        } else {
            Value::from(value as u64)
        }
    } else {
        serde_json::Number::from_f64(value)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

pub fn js_number_to_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value == f64::INFINITY {
        return "Infinity".into();
    }
    if value == f64::NEG_INFINITY {
        return "-Infinity".into();
    }
    if value == 0.0 {
        return "0".into();
    }
    let negative = value < 0.0;
    let absolute = value.abs();
    let scientific = format!("{absolute:e}");
    let (mantissa, exponent_text) = scientific
        .split_once('e')
        .unwrap_or((scientific.as_str(), "0"));
    let exponent: i32 = exponent_text.parse().unwrap_or(0);
    let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
    let digits: String = mantissa
        .chars()
        .filter(|character| *character != '.')
        .collect();
    let mut output = String::new();
    if (1e-6..1e21).contains(&absolute) {
        if exponent >= 0 {
            let point = (exponent + 1) as usize;
            if point >= digits.len() {
                output.push_str(&digits);
                for _ in 0..(point - digits.len()) {
                    output.push('0');
                }
            } else {
                output.push_str(&digits[..point]);
                output.push('.');
                output.push_str(&digits[point..]);
            }
        } else {
            output.push_str("0.");
            for _ in 0..(-exponent - 1) {
                output.push('0');
            }
            output.push_str(&digits);
        }
    } else {
        let mut characters = digits.chars();
        if let Some(first) = characters.next() {
            output.push(first);
        }
        let rest: String = characters.collect();
        if !rest.is_empty() {
            output.push('.');
            output.push_str(&rest);
        }
        output.push('e');
        if exponent >= 0 {
            output.push('+');
        }
        output.push_str(&exponent.to_string());
    }
    if negative {
        format!("-{output}")
    } else {
        output
    }
}

fn json_syntax_error(message: String) -> PortError {
    PortError {
        name: "SyntaxError".into(),
        message,
        code: None,
    }
}

fn js_position(text: &str, byte: usize) -> (usize, usize, usize) {
    let prefix = &text[..byte];
    let position = prefix.encode_utf16().count();
    let mut line = 1usize;
    let mut column = 0usize;
    let mut iter = prefix.chars().peekable();
    while let Some(character) = iter.next() {
        match character {
            '\r' => {
                line += 1;
                column = 0;
                if iter.peek() == Some(&'\n') {
                    iter.next();
                }
            }
            '\n' | '\u{2028}' | '\u{2029}' => {
                line += 1;
                column = 0;
            }
            other => column += other.len_utf16(),
        }
    }
    (position, line, column + 1)
}

fn json_at(base: &str, text: &str, byte: usize) -> PortError {
    let (position, line, column) = js_position(text, byte);
    json_syntax_error(format!(
        "{base} at position {position} (line {line} column {column})"
    ))
}

fn json_unexpected_token(text: &str, character: char) -> PortError {
    let length = text.encode_utf16().count();
    let snippet = if length <= 20 {
        format!("\"{text}\"")
    } else {
        let units: Vec<u16> = text.encode_utf16().take(10).collect();
        format!("\"{}\"...", String::from_utf16_lossy(&units))
    };
    json_syntax_error(format!(
        "Unexpected token '{character}', {snippet} is not valid JSON"
    ))
}

fn json_unexpected_end() -> PortError {
    json_syntax_error("Unexpected end of JSON input".into())
}

struct JsonParser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.pos += character.len_utf8();
        Some(character)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.bump();
        }
    }

    fn parse(&mut self) -> PortResult<Value> {
        let value = self.parse_value()?;
        self.skip_whitespace();
        if self.peek().is_some() {
            return Err(json_at(
                "Unexpected non-whitespace character after JSON",
                self.text,
                self.pos,
            ));
        }
        Ok(value)
    }

    fn parse_value(&mut self) -> PortResult<Value> {
        self.skip_whitespace();
        let Some(character) = self.peek() else {
            return Err(json_unexpected_end());
        };
        if self.pos == 0 && matches!(self.text, "NaN" | "Infinity" | "undefined") {
            return Err(json_syntax_error(format!(
                "\"{}\" is not valid JSON",
                self.text
            )));
        }
        match character {
            '{' => self.parse_object(),
            '[' => self.parse_array(),
            '"' => self.parse_string().map(Value::String),
            't' => self.parse_literal("true", Value::Bool(true)),
            'f' => self.parse_literal("false", Value::Bool(false)),
            'n' => self.parse_literal("null", Value::Null),
            '-' | '0'..='9' => self.parse_number(),
            other => Err(json_unexpected_token(self.text, other)),
        }
    }

    fn parse_literal(&mut self, word: &str, value: Value) -> PortResult<Value> {
        for expected in word.chars() {
            match self.peek() {
                None => return Err(json_unexpected_end()),
                Some(character) if character == expected => {
                    self.bump();
                }
                Some(character) => {
                    if character == '-' || character.is_ascii_digit() {
                        return Err(json_at("Unexpected number in JSON", self.text, self.pos));
                    }
                    if character == '"' {
                        return Err(json_at("Unexpected string in JSON", self.text, self.pos));
                    }
                    return Err(json_unexpected_token(self.text, character));
                }
            }
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> PortResult<Value> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.bump();
            if !matches!(self.peek(), Some('0'..='9')) {
                return Err(json_at(
                    "No number after minus sign in JSON",
                    self.text,
                    self.pos,
                ));
            }
        }
        match self.peek() {
            Some('0') => {
                self.bump();
                if matches!(self.peek(), Some('0'..='9')) {
                    return Err(json_at("Unexpected number in JSON", self.text, self.pos));
                }
            }
            Some('1'..='9') => {
                while matches!(self.peek(), Some('0'..='9')) {
                    self.bump();
                }
            }
            _ => {
                return Err(json_at(
                    "No number after minus sign in JSON",
                    self.text,
                    self.pos,
                ));
            }
        }
        if self.peek() == Some('.') {
            self.bump();
            if !matches!(self.peek(), Some('0'..='9')) {
                return Err(json_at(
                    "Unterminated fractional number in JSON",
                    self.text,
                    self.pos,
                ));
            }
            while matches!(self.peek(), Some('0'..='9')) {
                self.bump();
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.bump();
            if matches!(self.peek(), Some('+' | '-')) {
                self.bump();
            }
            if !matches!(self.peek(), Some('0'..='9')) {
                return Err(json_at(
                    "Exponent part is missing a number in JSON",
                    self.text,
                    self.pos,
                ));
            }
            while matches!(self.peek(), Some('0'..='9')) {
                self.bump();
            }
        }
        let number = self.text[start..self.pos]
            .parse::<f64>()
            .unwrap_or(f64::NAN);
        if number.is_finite() {
            Ok(js_number_value(number))
        } else {
            Ok(Value::Null)
        }
    }

    fn parse_hex_quad(&mut self) -> PortResult<u32> {
        let mut value = 0u32;
        for _ in 0..4 {
            match self.peek() {
                None => return Err(json_unexpected_end()),
                Some(character) if character.is_ascii_hexdigit() => {
                    value = value * 16 + character.to_digit(16).unwrap_or(0);
                    self.bump();
                }
                Some(_) => {
                    return Err(json_at("Bad Unicode escape in JSON", self.text, self.pos));
                }
            }
        }
        Ok(value)
    }

    fn parse_string(&mut self) -> PortResult<String> {
        self.bump();
        let mut output = String::new();
        loop {
            let Some(character) = self.peek() else {
                return Err(json_at("Unterminated string in JSON", self.text, self.pos));
            };
            match character {
                '"' => {
                    self.bump();
                    return Ok(output);
                }
                '\\' => {
                    self.bump();
                    let Some(escape) = self.peek() else {
                        return Err(json_unexpected_end());
                    };
                    match escape {
                        '"' | '\\' | '/' => {
                            output.push(escape);
                            self.bump();
                        }
                        'b' => {
                            output.push('\u{0008}');
                            self.bump();
                        }
                        'f' => {
                            output.push('\u{000c}');
                            self.bump();
                        }
                        'n' => {
                            output.push('\n');
                            self.bump();
                        }
                        'r' => {
                            output.push('\r');
                            self.bump();
                        }
                        't' => {
                            output.push('\t');
                            self.bump();
                        }
                        'u' => {
                            self.bump();
                            let code = self.parse_hex_quad()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                let mut paired = false;
                                if self.rest().starts_with("\\u") {
                                    let after = &self.rest()[2..];
                                    if after.len() >= 4 {
                                        let tail = &after[..4];
                                        if tail.chars().all(|value| value.is_ascii_hexdigit())
                                            && let Ok(low) = u32::from_str_radix(tail, 16)
                                            && (0xDC00..=0xDFFF).contains(&low)
                                        {
                                            self.pos += 6;
                                            let combined =
                                                0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                            output.push(
                                                char::from_u32(combined).unwrap_or('\u{FFFD}'),
                                            );
                                            paired = true;
                                        }
                                    }
                                }
                                if !paired {
                                    output.push('\u{FFFD}');
                                }
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                output.push('\u{FFFD}');
                            } else {
                                output.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                            }
                        }
                        _ => {
                            return Err(json_at(
                                "Bad escaped character in JSON",
                                self.text,
                                self.pos,
                            ));
                        }
                    }
                }
                character if (character as u32) < 0x20 => {
                    return Err(json_at(
                        "Bad control character in string literal in JSON",
                        self.text,
                        self.pos,
                    ));
                }
                character => {
                    output.push(character);
                    self.bump();
                }
            }
        }
    }

    fn parse_object(&mut self) -> PortResult<Value> {
        self.bump();
        self.skip_whitespace();
        let mut object = Map::new();
        if self.peek() == Some('}') {
            self.bump();
            return Ok(Value::Object(object));
        }
        let mut after_comma = false;
        loop {
            if self.peek() == Some('"') {
                let key = self.parse_string()?;
                self.skip_whitespace();
                if self.peek() != Some(':') {
                    return Err(json_at(
                        "Expected ':' after property name in JSON",
                        self.text,
                        self.pos,
                    ));
                }
                self.bump();
                let value = self.parse_value()?;
                object.insert(key, value);
            } else if after_comma {
                return Err(json_at(
                    "Expected double-quoted property name in JSON",
                    self.text,
                    self.pos,
                ));
            } else {
                return Err(json_at(
                    "Expected property name or '}' in JSON",
                    self.text,
                    self.pos,
                ));
            }
            self.skip_whitespace();
            match self.peek() {
                Some('}') => {
                    self.bump();
                    return Ok(Value::Object(object));
                }
                Some(',') => {
                    self.bump();
                    self.skip_whitespace();
                    after_comma = true;
                }
                None => {
                    return Err(json_at(
                        "Expected ',' or '}' after property value in JSON",
                        self.text,
                        self.pos,
                    ));
                }
                Some(_) => {
                    return Err(json_at(
                        "Expected ',' or '}' after property value in JSON",
                        self.text,
                        self.pos,
                    ));
                }
            }
        }
    }

    fn parse_array(&mut self) -> PortResult<Value> {
        self.bump();
        self.skip_whitespace();
        let mut items = Vec::new();
        if self.peek() == Some(']') {
            self.bump();
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_whitespace();
            match self.peek() {
                Some(']') => {
                    self.bump();
                    return Ok(Value::Array(items));
                }
                Some(',') => {
                    self.bump();
                    self.skip_whitespace();
                }
                None | Some(_) => {
                    return Err(json_at(
                        "Expected ',' or ']' after array element in JSON",
                        self.text,
                        self.pos,
                    ));
                }
            }
        }
    }
}

/// `JSON.parse` for configuration and agent files: V8's messages and JavaScript number semantics.
pub fn js_json_parse(text: &str) -> PortResult<Value> {
    JsonParser::new(text).parse()
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut prefix = PathBuf::from("/");
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::RootDir | Component::Prefix(_) => {}
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
        }
    }
    for part in parts {
        prefix.push(part);
    }
    prefix
}

/// `path.resolve(parts)` on a POSIX host: relative parts start at the current working directory.
pub fn js_resolve(parts: &[&str]) -> String {
    let mut path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    for part in parts {
        let candidate = Path::new(part);
        if candidate.is_absolute() {
            path = candidate.to_path_buf();
        } else {
            path.push(candidate);
        }
    }
    normalize_path(&path).to_string_lossy().into_owned()
}

/// `path.join(parts)`: later leading slashes stay beneath the earlier parts, and `..` is resolved lexically.
pub fn js_join(parts: &[&str]) -> String {
    let mut combined = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !combined.is_empty() && !combined.ends_with('/') {
            combined.push('/');
        }
        combined.push_str(part);
    }
    if combined.is_empty() {
        return String::new();
    }
    let absolute = combined.starts_with('/');
    let normalized = normalize_path(Path::new(&combined));
    let text = normalized.to_string_lossy().into_owned();
    if absolute {
        text
    } else {
        text.trim_start_matches('/').to_string()
    }
}

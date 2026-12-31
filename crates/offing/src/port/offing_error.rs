//! Port of `src/offing-error.ts`.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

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

/// A JavaScript string as UTF-16 code units, so lone surrogates survive slicing and JSON output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsString {
    units: Vec<u16>,
}

impl JsString {
    pub fn from_text(text: &str) -> Self {
        Self {
            units: decode_surrogate_markers(text),
        }
    }

    pub fn from_string(text: String) -> Self {
        Self::from_text(&text)
    }

    pub fn from_units(units: Vec<u16>) -> Self {
        Self { units }
    }

    pub fn units(&self) -> &[u16] {
        &self.units
    }

    pub fn len_utf16(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    pub fn to_rust_string(&self) -> Option<String> {
        String::from_utf16(&self.units).ok()
    }

    pub fn trim_end(&self) -> Self {
        let mut end = self.units.len();
        while end > 0
            && char::from_u32(u32::from(self.units[end - 1])).is_some_and(js_is_whitespace)
        {
            end -= 1;
        }
        Self::from_units(self.units[..end].to_vec())
    }
}

impl From<&str> for JsString {
    fn from(value: &str) -> Self {
        Self::from_text(value)
    }
}

impl From<String> for JsString {
    fn from(value: String) -> Self {
        Self::from_string(value)
    }
}

impl PartialEq<str> for JsString {
    fn eq(&self, other: &str) -> bool {
        self.units.iter().copied().eq(other.encode_utf16())
    }
}

impl PartialEq<&str> for JsString {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

impl PartialEq<String> for JsString {
    fn eq(&self, other: &String) -> bool {
        self == other.as_str()
    }
}

impl fmt::Display for JsString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&String::from_utf16_lossy(&self.units))
    }
}

pub type JsObject = IndexMap<String, JsValue>;

/// A JavaScript/JSON value that can also represent non-finite numbers and lone UTF-16 surrogates.
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Null,
    Bool(bool),
    Number(f64),
    String(JsString),
    Array(Vec<JsValue>),
    Object(JsObject),
}

impl JsValue {
    pub fn from_json(value: &Value) -> Self {
        if let Some(label) = js_non_finite_text(value) {
            return Self::Number(js_non_finite_number(label));
        }
        match value {
            Value::Null => Self::Null,
            Value::Bool(value) => Self::Bool(*value),
            Value::Number(number) => Self::Number(number.as_f64().unwrap_or(f64::NAN)),
            Value::String(text) => Self::String(JsString::from_text(text)),
            Value::Array(items) => Self::Array(items.iter().map(Self::from_json).collect()),
            Value::Object(object) => Self::Object(
                object
                    .iter()
                    .map(|(key, value)| (key.clone(), Self::from_json(value)))
                    .collect(),
            ),
        }
    }

    pub fn to_json_value(&self) -> Option<Value> {
        match self {
            Self::Null => Some(Value::Null),
            Self::Bool(value) => Some(Value::Bool(*value)),
            Self::Number(number) if number.is_finite() => Some(js_number_value(*number)),
            Self::Number(_) => None,
            Self::String(text) => text.to_rust_string().map(Value::String),
            Self::Array(items) => items
                .iter()
                .map(Self::to_json_value)
                .collect::<Option<Vec<_>>>()
                .map(Value::Array),
            Self::Object(object) => object
                .iter()
                .map(|(key, value)| Some((key.clone(), value.to_json_value()?)))
                .collect::<Option<Map<String, Value>>>()
                .map(Value::Object),
        }
    }

    pub fn as_object(&self) -> Option<&JsObject> {
        if let Self::Object(object) = self {
            Some(object)
        } else {
            None
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut JsObject> {
        if let Self::Object(object) = self {
            Some(object)
        } else {
            None
        }
    }

    pub fn as_array(&self) -> Option<&Vec<JsValue>> {
        if let Self::Array(items) = self {
            Some(items)
        } else {
            None
        }
    }

    pub fn as_array_mut(&mut self) -> Option<&mut Vec<JsValue>> {
        if let Self::Array(items) = self {
            Some(items)
        } else {
            None
        }
    }

    pub fn as_string(&self) -> Option<String> {
        if let Self::String(text) = self {
            text.to_rust_string()
        } else {
            None
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        if let Self::Number(number) = self {
            Some(*number)
        } else {
            None
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self, Self::Bool(_))
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Self::Array(_))
    }

    pub fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    pub fn get(&self, key: &str) -> Option<&JsValue> {
        match self {
            Self::Object(object) => object.get(key),
            _ => None,
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(value) => *value,
            Self::Number(number) => *number != 0.0 && !number.is_nan(),
            Self::String(text) => !text.is_empty(),
            Self::Array(_) | Self::Object(_) => true,
        }
    }
}

impl From<&str> for JsValue {
    fn from(value: &str) -> Self {
        Self::String(JsString::from_text(value))
    }
}

impl From<String> for JsValue {
    fn from(value: String) -> Self {
        Self::String(JsString::from_string(value))
    }
}

impl From<bool> for JsValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for JsValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<JsObject> for JsValue {
    fn from(value: JsObject) -> Self {
        Self::Object(value)
    }
}

impl From<Vec<JsValue>> for JsValue {
    fn from(value: Vec<JsValue>) -> Self {
        Self::Array(value)
    }
}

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
            Some(code) if code == E_NAMETOOLONG => ("ENAMETOOLONG", "name too long"),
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

fn rounded_shortest_digits(absolute: f64, digits: &str, exponent: i32) -> Option<String> {
    let precise = format!("{absolute:.50e}");
    let (mantissa, precise_exponent) = precise.split_once('e')?;
    let precise_exponent: i32 = precise_exponent.parse().ok()?;
    if precise_exponent != exponent {
        return None;
    }
    let exact_digits: String = mantissa
        .chars()
        .filter(|character| *character != '.')
        .collect();
    let length = digits.len();
    if length == 0 || length > 18 || exact_digits.len() < length + 1 {
        return None;
    }
    let prefix = &exact_digits[..length];
    let tail = &exact_digits[length..];
    let mut round_up = match tail.as_bytes().first().copied()? {
        b'0'..=b'4' => false,
        b'6'..=b'9' => true,
        b'5' => {
            tail.bytes().skip(1).any(|byte| byte != b'0')
                || (prefix.as_bytes()[length - 1] - b'0') % 2 == 1
        }
        _ => false,
    };
    let mut corrected: Vec<u8> = prefix.as_bytes().to_vec();
    if round_up {
        let mut index = length;
        loop {
            if index == 0 {
                return None;
            }
            index -= 1;
            if corrected[index] == b'9' {
                corrected[index] = b'0';
            } else {
                corrected[index] += 1;
                round_up = false;
                break;
            }
        }
        if round_up {
            return None;
        }
    }
    if corrected[0] == b'0' {
        return None;
    }
    String::from_utf8(corrected).ok()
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
    let mut digits: String = mantissa
        .chars()
        .filter(|character| *character != '.')
        .collect();
    if let Some(corrected) = rounded_shortest_digits(absolute, &digits, exponent)
        && corrected.len() == digits.len()
    {
        digits = corrected;
    }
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

fn json_unexpected_token(text: &str, byte: usize, character: char) -> PortError {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length = units.len();
    let snippet = if length <= 20 {
        format!("\"{}\"", String::from_utf16_lossy(&units))
    } else {
        let position = text[..byte].encode_utf16().count();
        let start = position.saturating_sub(10);
        let end = (position + 10).min(length);
        format!(
            "{}\"{}\"{}",
            if start > 0 { "..." } else { "" },
            String::from_utf16_lossy(&units[start..end]),
            if end < length { "..." } else { "" }
        )
    };
    json_syntax_error(format!(
        "Unexpected token '{character}', {snippet} is not valid JSON"
    ))
}

fn random_token() -> String {
    let mut first = RandomState::new().build_hasher();
    first.write_u8(0);
    let mut second = RandomState::new().build_hasher();
    second.write_u8(1);
    format!("{:016x}{:016x}", first.finish(), second.finish())
}

/// Process-random marker key, so ordinary JSON cannot forge a non-finite number.
fn non_finite_key() -> &'static str {
    static KEY: OnceLock<String> = OnceLock::new();
    KEY.get_or_init(|| format!("\u{0}offing:non-finite:{}", random_token()))
}

/// Process-random escape for a lone UTF-16 surrogate kept inside a Rust string. Its characters
/// are valid path/config text so ordinary validation sees one non-ASCII token, not separators.
fn surrogate_prefix() -> &'static str {
    static PREFIX: OnceLock<String> = OnceLock::new();
    PREFIX.get_or_init(|| format!("\u{E000}offing-surrogate-{}u", random_token()))
}

fn surrogate_marker(unit: u16) -> String {
    format!("{}{:04x};", surrogate_prefix(), unit)
}

fn marker_end(text: &str, at: usize, prefix: &str) -> Option<(u16, usize)> {
    if !text[at..].starts_with(prefix) {
        return None;
    }
    let hex_at = at + prefix.len();
    let bytes = text.as_bytes();
    if hex_at + 5 > bytes.len()
        || !bytes[hex_at..hex_at + 4].iter().all(u8::is_ascii_hexdigit)
        || bytes[hex_at + 4] != b';'
    {
        return None;
    }
    let hex = std::str::from_utf8(&bytes[hex_at..hex_at + 4]).ok()?;
    let unit = u16::from_str_radix(hex, 16).ok()?;
    Some((unit, hex_at + 5))
}

/// The UTF-16 code units of a Settings string, including decoded lone surrogates.
pub fn js_text_units(text: &str) -> Vec<u16> {
    let prefix = surrogate_prefix();
    if !text.contains('\u{E000}') {
        return text.encode_utf16().collect();
    }
    let mut units = Vec::new();
    let mut at = 0usize;
    while at < text.len() {
        if let Some((unit, next)) = marker_end(text, at, prefix) {
            units.push(unit);
            at = next;
            continue;
        }
        let Some(character) = text[at..].chars().next() else {
            break;
        };
        let mut buffer = [0u16; 2];
        units.extend_from_slice(character.encode_utf16(&mut buffer));
        at += character.len_utf8();
    }
    units
}

/// Text with lone-surrogate markers replaced by U+FFFD, for Rust error strings.
pub fn js_lossy_text(text: &str) -> String {
    let prefix = surrogate_prefix();
    if !text.contains('\u{E000}') {
        return text.to_string();
    }
    let mut output = String::new();
    let mut at = 0usize;
    while at < text.len() {
        if let Some((_, next)) = marker_end(text, at, prefix) {
            output.push('\u{FFFD}');
            at = next;
            continue;
        }
        let Some(character) = text[at..].chars().next() else {
            break;
        };
        output.push(character);
        at += character.len_utf8();
    }
    output
}

fn decode_surrogate_markers(text: &str) -> Vec<u16> {
    js_text_units(text)
}

pub fn js_non_finite_text(value: &Value) -> Option<&str> {
    let object = value.as_object()?;
    if object.len() != 1 {
        return None;
    }
    object.get(non_finite_key())?.as_str()
}

pub fn js_non_finite_number(label: &str) -> f64 {
    match label {
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => f64::NAN,
    }
}

pub fn js_non_finite_value(label: &str) -> Value {
    let mut object = Map::new();
    object.insert(non_finite_key().into(), Value::String(label.to_string()));
    Value::Object(object)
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
            other => Err(json_unexpected_token(self.text, self.pos, other)),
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
                    return Err(json_unexpected_token(self.text, self.pos, character));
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
        } else if number.is_nan() {
            Ok(js_non_finite_value("NaN"))
        } else if number.is_sign_negative() {
            Ok(js_non_finite_value("-Infinity"))
        } else {
            Ok(js_non_finite_value("Infinity"))
        }
    }

    fn parse_hex_quad(&mut self) -> PortResult<u32> {
        let mut value = 0u32;
        for _ in 0..4 {
            match self.peek() {
                Some(character) if character.is_ascii_hexdigit() => {
                    value = value * 16 + character.to_digit(16).unwrap_or(0);
                    self.bump();
                }
                _ => return Err(json_at("Bad Unicode escape in JSON", self.text, self.pos)),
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
                                    let bytes = after.as_bytes();
                                    if bytes.len() >= 4
                                        && bytes[..4].iter().all(u8::is_ascii_hexdigit)
                                        && let Ok(tail) = std::str::from_utf8(&bytes[..4])
                                        && let Ok(low) = u32::from_str_radix(tail, 16)
                                        && (0xDC00..=0xDFFF).contains(&low)
                                    {
                                        self.pos += 6;
                                        let combined =
                                            0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                        output.push(char::from_u32(combined).unwrap_or('\u{FFFD}'));
                                        paired = true;
                                    }
                                }
                                if !paired {
                                    output.push_str(&surrogate_marker(code as u16));
                                }
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                output.push_str(&surrogate_marker(code as u16));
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
    let has_root = path.has_root();
    let mut prefix = None;
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(value) => prefix = Some(value.as_os_str().to_os_string()),
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                if parts.last().is_some_and(|part| part != "..") {
                    parts.pop();
                } else if !has_root && prefix.is_none() {
                    parts.push("..".into());
                }
            }
            Component::Normal(part) => parts.push(part.to_os_string()),
        }
    }
    let mut result = PathBuf::new();
    if let Some(prefix) = prefix {
        result.push(prefix);
    }
    if has_root {
        result.push(std::path::MAIN_SEPARATOR.to_string());
    }
    for part in parts {
        result.push(part);
    }
    result
}

/// `path.resolve(parts)`: relative parts start at the current working directory.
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
        if !combined.is_empty() && !combined.ends_with('/') && !combined.ends_with('\\') {
            combined.push(std::path::MAIN_SEPARATOR);
        }
        combined.push_str(part);
    }
    if combined.is_empty() {
        return String::new();
    }
    let absolute = Path::new(&combined).is_absolute();
    let normalized = normalize_path(Path::new(&combined));
    let text = normalized.to_string_lossy().into_owned();
    if absolute {
        text
    } else {
        text.trim_start_matches('/')
            .trim_start_matches('\\')
            .to_string()
    }
}

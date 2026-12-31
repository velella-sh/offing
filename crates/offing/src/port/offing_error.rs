//! Port of `src/offing-error.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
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
        _ => ("EIO", "i/o error"),
    };
    PortError {
        name: "Error".into(),
        message: format!("{code}: {description}, {action} '{path}'"),
        code: Some(code.into()),
    }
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
    if value == 0.0 {
        return "0".into();
    }
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{value:.0}");
    }
    if value.is_nan() {
        return "NaN".into();
    }
    if value == f64::INFINITY {
        return "Infinity".into();
    }
    if value == f64::NEG_INFINITY {
        return "-Infinity".into();
    }
    if let Some(number) = serde_json::Number::from_f64(value) {
        let text = number.to_string();
        if let Some((mantissa, exponent)) = text.split_once(['e', 'E'])
            && !exponent.starts_with('-')
            && !exponent.starts_with('+')
        {
            return format!("{mantissa}e+{exponent}");
        }
        text
    } else {
        value.to_string()
    }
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

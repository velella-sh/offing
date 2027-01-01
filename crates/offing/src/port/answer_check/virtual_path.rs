//! Port of `src/answer-check/virtual-path.ts`.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VirtualPath {
    Path(String),
    Reason(String),
}

/// Splits a document into lines on CRLF, LF, or CR, keeping a trailing empty line like `String.split`.
pub(crate) fn split_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                lines.push(&text[start..index]);
                if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                    index += 2;
                } else {
                    index += 1;
                }
                start = index;
            }
            b'\n' => {
                lines.push(&text[start..index]);
                index += 1;
                start = index;
            }
            _ => index += 1,
        }
    }
    lines.push(&text[start..]);
    lines
}

pub fn valid_virtual_path(path: &str) -> bool {
    path.encode_utf16().count() <= 256
        && path.split('/').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
                && !part.ends_with('.')
                && !part.eq_ignore_ascii_case(".git")
                && !reserved_device_name(part)
        })
}

fn reserved_device_name(part: &str) -> bool {
    let lower = part.to_ascii_lowercase();
    for prefix in ["con", "prn", "aux", "nul"] {
        if lower == prefix || lower.starts_with(&format!("{prefix}.")) {
            return true;
        }
    }
    for prefix in ["com", "lpt"] {
        let Some(rest) = lower.strip_prefix(prefix) else {
            continue;
        };
        let mut characters = rest.chars();
        let Some(digit) = characters.next() else {
            continue;
        };
        if !digit.is_ascii_digit() {
            continue;
        }
        match characters.next() {
            None | Some('.') => return true,
            _ => {}
        }
    }
    false
}

fn default_path(language: &str) -> Option<&'static str> {
    Some(match language {
        "dockerfile" | "docker" => "Dockerfile",
        "json" | "jsonc" | "package-json" => "package.json",
        "github-actions" => ".github/workflows/example.yml",
        "kubernetes" => "deployment.yaml",
        "gitlab-ci" => ".gitlab-ci.yml",
        "requirements.txt" => "requirements.txt",
        "go.mod" => "go.mod",
        "pom.xml" => "pom.xml",
        "build.gradle" => "build.gradle",
        "toml" | "pyproject" => "pyproject.toml",
        "javascript" | "js" => "example.js",
        "typescript" | "ts" => "example.ts",
        "tsx" => "example.tsx",
        "python" | "py" => "example.py",
        "go" => "example.go",
        "java" => "Example.java",
        "csharp" | "cs" => "Example.cs",
        _ => return None,
    })
}

static JOBS_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^jobs\s*:").expect("jobs pattern"));
static USES_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s+(?:-\s+)?(?:uses|runs-on)\s*:").expect("uses pattern"));
static API_VERSION_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^apiVersion\s*:").expect("apiVersion pattern"));
static KIND_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^kind\s*:").expect("kind pattern"));

pub fn infer_yaml_path(content: &str) -> Option<String> {
    let normalized = content.replace('\r', "\n");
    if JOBS_PATTERN.is_match(&normalized) && USES_PATTERN.is_match(&normalized) {
        return Some(".github/workflows/example.yml".to_owned());
    }
    if API_VERSION_PATTERN.is_match(&normalized) && KIND_PATTERN.is_match(&normalized) {
        return Some("deployment.yaml".to_owned());
    }
    None
}

fn strip_label_prefix(label: &str) -> &str {
    label
        .strip_prefix("path=")
        .or_else(|| label.strip_prefix("file="))
        .unwrap_or(label)
}

pub fn virtual_path(language: &str, label: Option<&str>, content: &str) -> VirtualPath {
    let format = default_path(language);
    let yaml = language == "yaml" || language == "yml";
    if format.is_none() && !yaml {
        return VirtualPath::Reason("unsupported-language".to_owned());
    }
    if let Some(label) = label {
        let path = strip_label_prefix(label);
        return if valid_virtual_path(path) {
            VirtualPath::Path(path.to_owned())
        } else {
            VirtualPath::Reason("invalid-virtual-path".to_owned())
        };
    }
    let inferred = format
        .map(str::to_owned)
        .or_else(|| infer_yaml_path(content));
    match inferred {
        Some(path) => VirtualPath::Path(path),
        None => VirtualPath::Reason("unsupported-language".to_owned()),
    }
}

static WORKFLOW_PATH_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\.github/workflows/[^/]+\.ya?ml$").expect("workflow path pattern")
});

/// Use detector-owned staging names. A reported virtual path is only a label.
pub fn snippet_stage_path(language: &str, label: &str, content: &str) -> Option<String> {
    if language == "yaml" || language == "yml" {
        if WORKFLOW_PATH_PATTERN.is_match(label) {
            return Some(".github/workflows/example.yml".to_owned());
        }
        if label == ".gitlab-ci.yml" {
            return Some(".gitlab-ci.yml".to_owned());
        }
    }
    match virtual_path(language, None, content) {
        VirtualPath::Path(path) => Some(path),
        VirtualPath::Reason(_) => None,
    }
}

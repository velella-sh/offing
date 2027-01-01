//! Port of `src/drift/types.ts`, plus package-local identities and adapters for the drift collectors.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::github_actions_matrix::{Document, Node, ScalarValue, map_get};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::detectors::package_support::{locale_cmp, resolve_path};
use crate::port::required::{CoreResult, js_number};

/// One place a repository states a runtime version, exactly as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePin {
    pub path: String,
    pub line: usize,
    pub source: String,
    pub raw: String,
    pub kind: PinKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unresolved: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PinKind {
    Pin,
    Floor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    Release(String),
    Unresolved(String),
}

impl Resolved {
    pub fn release(value: impl Into<String>) -> Self {
        Self::Release(value.into())
    }

    pub fn unresolved(value: impl Into<String>) -> Self {
        Self::Unresolved(value.into())
    }

    pub fn apply_to(self, pin: &mut RuntimePin) {
        match self {
            Self::Release(release) => pin.release = Some(release),
            Self::Unresolved(reason) => pin.unresolved = Some(reason),
        }
    }
}

impl RuntimePin {
    pub fn new(path: &str, line: usize, source: &str, raw: &str, kind: PinKind) -> Self {
        Self {
            path: path.to_owned(),
            line,
            source: source.to_owned(),
            raw: raw.to_owned(),
            kind,
            group: None,
            release: None,
            unresolved: None,
            scope: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDrift {
    pub runtime: String,
    pub pins: Vec<RuntimePin>,
    pub releases: Vec<String>,
    pub floor_conflicts: Vec<RuntimePin>,
    pub drifted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriftReport {
    pub schema_version: String,
    pub runtimes: Vec<RuntimeDrift>,
}

pub trait DriftSource {
    fn runtime(&self) -> &str;
    fn collect(&self, root: &str) -> CoreResult<Vec<RuntimePin>>;
    fn align(&self, _pin: &RuntimePin, _line_text: &str, _release: &str) -> Option<String> {
        None
    }
}

pub type AlignFn = fn(&RuntimePin, &str, &str) -> Option<String>;

#[derive(Clone, Copy)]
pub struct DriftCollector {
    pub runtime: &'static str,
    pub collect: fn(&str) -> CoreResult<Vec<RuntimePin>>,
    pub align: Option<AlignFn>,
}

impl DriftSource for DriftCollector {
    fn runtime(&self) -> &str {
        self.runtime
    }

    fn collect(&self, root: &str) -> CoreResult<Vec<RuntimePin>> {
        (self.collect)(root)
    }

    fn align(&self, pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
        (self.align?)(pin, line_text, release)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageReference {
    pub registry: String,
    pub repository: String,
    pub tag: Option<String>,
    pub digest: Option<String>,
}

pub fn parse_image_ref(value: &str) -> Option<ImageReference> {
    let parsed = crate::port::detectors::container::parse_image::parse_image_reference(value)
        .ok()
        .flatten()?;
    let object = parsed.as_object()?;
    Some(ImageReference {
        registry: object.get("registry")?.as_str()?.to_owned(),
        repository: object.get("repository")?.as_str()?.to_owned(),
        tag: object.get("tag").and_then(Value::as_str).map(str::to_owned),
        digest: object
            .get("digest")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

pub fn node_lts_codename(name: &str) -> Option<String> {
    velella_ebb::image_variants::codename("nodejs-lts", name)
        .and_then(|row| row.get("version"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

pub fn js_is_whitespace(character: char) -> bool {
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

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(js_is_whitespace)
}

pub fn js_trim_start(text: &str) -> &str {
    text.trim_start_matches(js_is_whitespace)
}

const JS_SPACE_INNER: &str = r"\x{0009}-\x{000D} \x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";
const JS_NON_SPACE_CLASS: &str = r"[^\x{0009}-\x{000D} \x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";
const JS_DOT_CLASS: &str = r"[^\n\r\x{2028}\x{2029}]";

/// Rewrites a JavaScript regular expression source into the equivalent Rust `regex` source for
/// whitespace, dot, digit, and word classes. Lookarounds and backreferences are left for `fancy_regex`.
pub fn js_pattern(pattern: &str) -> String {
    let mut output = String::with_capacity(pattern.len() + 64);
    let mut chars = pattern.chars();
    let mut in_class = false;
    while let Some(character) = chars.next() {
        if character == '\\' {
            let Some(next) = chars.next() else {
                output.push('\\');
                break;
            };
            match next {
                's' if in_class => output.push_str(JS_SPACE_INNER),
                's' => {
                    output.push('[');
                    output.push_str(JS_SPACE_INNER);
                    output.push(']');
                }
                'S' if in_class => output.push_str(r"\s\S"),
                'S' => output.push_str(JS_NON_SPACE_CLASS),
                'd' if in_class => output.push_str("0-9"),
                'd' => output.push_str("[0-9]"),
                'w' if in_class => output.push_str("A-Za-z0-9_"),
                'w' => output.push_str("[A-Za-z0-9_]"),
                _ => {
                    output.push('\\');
                    output.push(next);
                }
            }
        } else if in_class {
            if character == ']' {
                in_class = false;
            }
            output.push(character);
        } else if character == '[' {
            in_class = true;
            output.push(character);
        } else if character == '.' {
            output.push_str(JS_DOT_CLASS);
        } else {
            output.push(character);
        }
    }
    output
}

/// JavaScript `string.split(/\r?\n/)`: only a CR before LF is removed, never a trailing lone CR.
pub fn split_crlf_lines(contents: &str) -> Vec<&str> {
    let segments: Vec<&str> = contents.split('\n').collect();
    let last = segments.len().saturating_sub(1);
    segments
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            if index < last {
                line.strip_suffix('\r').unwrap_or(line)
            } else {
                line
            }
        })
        .collect()
}

pub fn js_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(&js_pattern(pattern))
}

pub fn js_fancy_regex(pattern: &str) -> Result<fancy_regex::Regex, fancy_regex::Error> {
    fancy_regex::Regex::new(&js_pattern(pattern))
}

pub fn path_basename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn native_parent_basename(path: &str) -> String {
    Path::new(path)
        .parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn native_dirname(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        _ => ".".to_owned(),
    }
}

pub fn posix_dirname(path: &str) -> String {
    match path.rfind('/') {
        None => ".".to_owned(),
        Some(0) => "/".to_owned(),
        Some(index) => {
            let prefix = path[..index].trim_end_matches('/');
            if prefix.is_empty() {
                "/".to_owned()
            } else {
                prefix.to_owned()
            }
        }
    }
}

pub fn posix_join(parts: &[&str]) -> String {
    let mut segments: Vec<&str> = Vec::new();
    let mut absolute = false;
    for part in parts {
        if part.starts_with('/') {
            absolute = true;
            segments.clear();
        }
        for segment in part.split('/') {
            match segment {
                "" | "." => {}
                ".." => {
                    if segments.last().is_some_and(|last| *last != "..") {
                        segments.pop();
                    } else if !absolute {
                        segments.push("..");
                    }
                }
                other => segments.push(other),
            }
        }
    }
    let joined = segments.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

pub fn walk_files<K: Copy>(
    root: &str,
    skipped_directories: &[&str],
    classify: &dyn Fn(&str, &str) -> Option<K>,
) -> Vec<(K, String)> {
    let mut files = Vec::new();
    walk_files_into(root, 0, skipped_directories, classify, &mut files);
    files
}

fn walk_files_into<K: Copy>(
    directory: &str,
    depth: usize,
    skipped_directories: &[&str],
    classify: &dyn Fn(&str, &str) -> Option<K>,
    files: &mut Vec<(K, String)>,
) {
    if depth > 8 || files.len() >= 2000 {
        return;
    }
    let Ok(read) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            file_type.is_dir(),
            file_type.is_file(),
            file_type.is_symlink(),
        ));
    }
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    for (name, is_directory, is_file, is_symlink) in entries {
        if is_symlink {
            continue;
        }
        if is_directory {
            if !skipped_directories.contains(&name.as_str()) {
                let child = resolve_path(directory, &[&name]);
                walk_files_into(&child, depth + 1, skipped_directories, classify, files);
            }
        } else if is_file && let Some(kind) = classify(&name, directory) {
            files.push((kind, resolve_path(directory, &[&name])));
        }
    }
}

pub fn read_text_optional(path: &str) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn yaml_document(contents: &str) -> Option<Document> {
    yaml::parse_single(contents).ok().flatten()
}

pub fn workflow_document(contents: &str) -> Option<Document> {
    yaml::parse_single_preserving_aliases(contents)
        .ok()
        .flatten()
}

/// Parse Dockerfile declarations after applying JavaScript line-level whitespace trimming.
pub fn dockerfile_declarations(contents: &str) -> Vec<DockerfileDeclaration> {
    let normalized = contents
        .split('\n')
        .map(|line| js_trim(line.strip_suffix('\r').unwrap_or(line)))
        .collect::<Vec<_>>()
        .join("\n");
    parse_dockerfile(&normalized)
}

pub fn node_text(node: &Node) -> Option<String> {
    if yaml::is_alias_scalar(node) {
        return None;
    }
    let scalar = node.scalar()?;
    match &scalar.value {
        ScalarValue::String(text) => Some(js_trim(text).to_owned()),
        ScalarValue::Number(number) => {
            let text = scalar
                .source
                .clone()
                .unwrap_or_else(|| js_number(number.as_f64().unwrap_or(f64::NAN)));
            Some(js_trim(&text).to_owned())
        }
        ScalarValue::Bool(_) | ScalarValue::Null => None,
    }
}

pub fn map_node<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    map_get(node, key)
}

pub fn json_line(value: &Value) -> usize {
    value
        .get("line")
        .and_then(Value::as_u64)
        .or_else(|| {
            value
                .get("line")
                .and_then(Value::as_f64)
                .map(|line| line.max(0.0) as u64)
        })
        .unwrap_or(0) as usize
}

pub fn json_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

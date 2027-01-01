//! Port of `src/detectors/python/shared.ts`.

use crate::port::detectors::package_support::locale_cmp;
use crate::port::detectors::python::toml_parser::{TOML_DATE_MARKER, parse_toml};
use crate::port::detectors::python::types::{
    Declaration, Dependencies, DirectDependency, ResolvedVersions,
};
use crate::port::required::js_trim;
use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

static PACKAGE_NAME_SEPARATORS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[-_.]+").expect("package separators"));
static REQUIREMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z0-9][A-Za-z0-9._-]*)(?:\[[^\]]+\])?").expect("requirement")
});
static VCS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:git\+|https?:)").expect("vcs"));
static EXACT_PIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^===?\s*([^\s,;]+)$").expect("exact pin"));
static KEY_SPECIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[.*+?^${}()|\[\]\\]").expect("key special"));

pub fn js_split_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

pub fn as_record(value: &Value) -> Option<&Value> {
    value.is_object().then_some(value)
}

pub fn normalize_package_name(value: &str) -> String {
    PACKAGE_NAME_SEPARATORS
        .replace_all(&js_trim(value).to_lowercase(), "-")
        .into_owned()
}

pub fn line_containing(contents: &str, needle: &str) -> f64 {
    let normalized = needle.to_lowercase();
    for (index, line) in js_split_lines(contents).into_iter().enumerate() {
        if line.to_lowercase().contains(&normalized) {
            return (index + 1) as f64;
        }
    }
    1.0
}

fn escape_key(key: &str) -> String {
    KEY_SPECIAL.replace_all(key, r"\$0").into_owned()
}

pub fn key_declaration_line(contents: &str, key: &str) -> f64 {
    let escaped = escape_key(key);
    let pattern = format!(r#"(?i)^\s*["']?{escaped}["']?\s*="#);
    if let Ok(declaration) = Regex::new(&pattern) {
        for (index, line) in js_split_lines(contents).into_iter().enumerate() {
            if declaration.is_match(line) {
                return (index + 1) as f64;
            }
        }
    }
    line_containing(contents, key)
}

pub fn parse_requirement(value: &str) -> Option<(String, String)> {
    let clean = js_trim(value);
    if clean.is_empty() || clean.starts_with('#') || clean.starts_with('-') || VCS.is_match(clean) {
        return None;
    }
    let found = REQUIREMENT.captures(clean)?;
    let raw_name = found.get(1)?.as_str();
    let matched = found.get(0)?.as_str();
    let rest = clean[matched.len()..].trim_start();
    if rest.contains(['\r', '\n', '\u{2028}', '\u{2029}']) {
        return None;
    }
    let constraint = rest.split(';').next().map(js_trim).unwrap_or("").to_owned();
    Some((normalize_package_name(raw_name), constraint))
}

pub fn add_dependency(
    target: &mut Dependencies,
    path: &str,
    contents: &str,
    raw_name: &str,
    constraint: &str,
    explicit_line: Option<f64>,
) {
    let name = normalize_package_name(raw_name);
    if name.is_empty() || target.contains_key(&name) {
        return;
    }
    target.insert(
        name.clone(),
        DirectDependency {
            name,
            path: path.to_owned(),
            line: explicit_line.unwrap_or_else(|| key_declaration_line(contents, raw_name)),
            constraint: constraint.to_owned(),
            notebook: None,
        },
    );
}

pub fn add_exact_pin(resolved: &mut ResolvedVersions, name: &str, constraint: &str) {
    if let Some(found) = EXACT_PIN.captures(constraint)
        && let Some(exact) = found.get(1)
    {
        add_resolved(resolved, name, &Value::String(exact.as_str().to_owned()));
    }
}

pub fn add_resolved(target: &mut ResolvedVersions, raw_name: &str, raw_version: &Value) {
    let Value::String(text) = raw_version else {
        return;
    };
    let trimmed = js_trim(text);
    let version = trimmed
        .trim_start_matches(|character: char| {
            matches!(character, '=' | '~' | '<' | '>' | '!' | '^') || character.is_whitespace()
        })
        .to_owned();
    if version.is_empty() {
        return;
    }
    let name = normalize_package_name(raw_name);
    target.entry(name).or_default().insert(version);
}

pub fn toml_document_json_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(text) = map.get(TOML_DATE_MARKER).and_then(Value::as_str)
            {
                return Value::String(text.to_owned());
            }
            let converted: Map<String, Value> = map
                .iter()
                .map(|(key, item)| (key.clone(), toml_document_json_value(item)))
                .collect();
            Value::Object(converted)
        }
        Value::Array(items) => Value::Array(items.iter().map(toml_document_json_value).collect()),
        other => other.clone(),
    }
}

pub fn toml_serialized_json(value: &Value) -> String {
    serde_json::to_string(&toml_document_json_value(value)).unwrap_or_default()
}

pub fn parse_toml_document_typed(contents: &str) -> Option<Value> {
    let document = parse_toml(contents)?;
    match document {
        Value::Object(map) => Some(Value::Object(map)),
        _ => None,
    }
}

pub fn parse_toml_document(contents: &str) -> Option<Value> {
    parse_toml_document_typed(contents).map(|document| toml_document_json_value(&document))
}

pub fn sorted_unique(values: &ResolvedVersions, name: &str) -> Vec<String> {
    let mut versions: Vec<String> = values
        .get(name)
        .map(|set| set.iter().cloned().collect())
        .unwrap_or_default();
    versions.sort_by(|left, right| locale_cmp(left, right));
    versions
}

#[allow(dead_code)]
pub fn declaration_sort_key(declaration: &Declaration) -> (&str, f64) {
    (&declaration.path, declaration.line)
}

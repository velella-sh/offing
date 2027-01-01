//! Port of `src/detectors/php/parse-composer-json.ts`.

use crate::port::detectors::json_lines::{MAXIMUM_INPUT_BYTES, member, read_json_lines};
use crate::port::required::{CoreResult, js_trim};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_PACKAGE_NAME_LENGTH: usize = 256;
static VENDOR_SEGMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?i)[a-z0-9]+(?:[_.-][a-z0-9]+)*$").expect("vendor segment"));
static NAME_SEGMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?i)[a-z0-9]+(?:(?:[_.]|--?)[a-z0-9]+)*$").expect("name segment")
});

pub fn is_composer_package_name(key: &str) -> bool {
    let length = key.encode_utf16().count();
    if length == 0 || length > MAXIMUM_PACKAGE_NAME_LENGTH {
        return false;
    }
    let Some(slash) = key.find('/') else {
        return false;
    };
    if slash == 0 || key.rfind('/') != Some(slash) {
        return false;
    }
    let vendor = &key[..slash];
    let name = &key[slash + 1..];
    !vendor.is_empty()
        && !name.is_empty()
        && VENDOR_SEGMENT.is_match(vendor)
        && NAME_SEGMENT.is_match(name)
}

fn node_kind(node: Option<&Value>) -> Option<&str> {
    node?.get("kind").and_then(Value::as_str)
}

fn node_line(node: &Value) -> f64 {
    node.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn literal_constraint(node: Option<&Value>) -> Option<Value> {
    let node = node?;
    if node_kind(Some(node)) != Some("string") {
        return None;
    }
    let value = js_trim(node.get("value").and_then(Value::as_str)?);
    if value.is_empty() || value == "*" || value.contains("${") {
        return None;
    }
    Some(json!({"value": value, "line": node_line(node)}))
}

fn packages_from(section: Option<&Value>, dev: bool) -> Vec<Value> {
    let Some(section) = section else {
        return Vec::new();
    };
    if node_kind(Some(section)) != Some("object") {
        return Vec::new();
    }
    let mut packages: IndexMap<String, Value> = IndexMap::new();
    for entry in section
        .get("members")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(key) = entry.get("key").and_then(Value::as_str) else {
            continue;
        };
        if key == "php" || key.starts_with("ext-") {
            continue;
        }
        if !is_composer_package_name(key) {
            continue;
        }
        let value = entry.get("value");
        let Some(constraint) = literal_constraint(value) else {
            continue;
        };
        let line = constraint
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let value_text = constraint
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        packages.insert(
            key.to_owned(),
            json!({
                "kind": "package",
                "name": key,
                "value": value_text,
                "dev": dev,
                "line": line,
            }),
        );
    }
    packages.into_values().collect()
}

pub fn parse_composer_json(contents: &str) -> CoreResult<Vec<Value>> {
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let Some(root) = root.as_ref() else {
        return Ok(Vec::new());
    };
    if node_kind(Some(root)) != Some("object") {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let require = member(Some(root), "require")?.and_then(|entry| entry.get("value").cloned());
    let php = member(require.as_ref(), "php")?.and_then(|entry| entry.get("value").cloned());
    if let Some(php) = literal_constraint(php.as_ref()) {
        let value = php
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let line = php.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        declarations.push(json!({"kind": "require-php", "value": value, "line": line}));
    }
    declarations.extend(packages_from(require.as_ref(), false));
    let require_dev =
        member(Some(root), "require-dev")?.and_then(|entry| entry.get("value").cloned());
    declarations.extend(packages_from(require_dev.as_ref(), true));

    let config = member(Some(root), "config")?.and_then(|entry| entry.get("value").cloned());
    let platform =
        member(config.as_ref(), "platform")?.and_then(|entry| entry.get("value").cloned());
    let platform_php =
        member(platform.as_ref(), "php")?.and_then(|entry| entry.get("value").cloned());
    if let Some(platform_php) = literal_constraint(platform_php.as_ref()) {
        let value = platform_php
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let line = platform_php
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        declarations.push(json!({"kind": "platform-php", "value": value, "line": line}));
    }
    Ok(declarations)
}

pub static MAXIMUM_INPUT_BYTES_VALUE: usize = MAXIMUM_INPUT_BYTES;

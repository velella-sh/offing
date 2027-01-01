//! Port of `src/detectors/php/parse-composer-lock.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::detectors::php::parse_composer_json::is_composer_package_name;
use crate::port::required::{CoreResult, js_trim};
use serde_json::{Value, json};

fn node_kind(node: Option<&Value>) -> Option<&str> {
    node?.get("kind").and_then(Value::as_str)
}

fn node_line(node: &Value) -> f64 {
    node.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

fn literal_version(node: Option<&Value>) -> Option<(String, f64)> {
    let node = node?;
    if node_kind(Some(node)) != Some("string") {
        return None;
    }
    let value = js_trim(node.get("value").and_then(Value::as_str)?);
    if value.is_empty() || value == "*" || value.contains("${") {
        return None;
    }
    Some((value.to_owned(), node_line(node)))
}

fn abandoned_from(node: Option<&Value>) -> Option<(Value, f64)> {
    let node = node?;
    match node_kind(Some(node)) {
        Some("boolean") => Some((
            node.get("value").cloned().unwrap_or(Value::Bool(false)),
            node_line(node),
        )),
        Some("string") => {
            let replacement = js_trim(node.get("value").and_then(Value::as_str)?);
            if replacement.is_empty() || replacement.contains("${") {
                return None;
            }
            Some((Value::String(replacement.to_owned()), node_line(node)))
        }
        _ => None,
    }
}

fn packages_from(section: Option<&Value>, dev: bool) -> Vec<Value> {
    let Some(section) = section else {
        return Vec::new();
    };
    if node_kind(Some(section)) != Some("array") {
        return Vec::new();
    }
    let mut packages = Vec::new();
    for item in section
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if node_kind(Some(item)) != Some("object") {
            continue;
        }
        let name_node = member(Some(item), "name")
            .ok()
            .flatten()
            .and_then(|entry| entry.get("value").cloned());
        let Some(name_node) = name_node else {
            continue;
        };
        if node_kind(Some(&name_node)) != Some("string") {
            continue;
        }
        let name = name_node.get("value").and_then(Value::as_str).unwrap_or("");
        if !is_composer_package_name(name) {
            continue;
        }
        let version_node = member(Some(item), "version")
            .ok()
            .flatten()
            .and_then(|entry| entry.get("value").cloned());
        let Some((version, line)) = literal_version(version_node.as_ref()) else {
            continue;
        };
        let abandoned_node = member(Some(item), "abandoned")
            .ok()
            .flatten()
            .and_then(|entry| entry.get("value").cloned());
        let abandoned_field = abandoned_from(abandoned_node.as_ref());
        let abandoned = abandoned_field
            .as_ref()
            .map(|(value, _)| value.clone())
            .unwrap_or(Value::Bool(false));
        let mut declaration = json!({
            "kind": "locked-package",
            "name": name,
            "value": version,
            "line": line,
            "dev": dev,
            "abandoned": abandoned,
        });
        if let Some((_, abandoned_line)) = abandoned_field
            && let Some(object) = declaration.as_object_mut()
        {
            object.insert("abandonedLine".to_owned(), json!(abandoned_line));
        }
        packages.push(declaration);
    }
    packages
}

pub fn parse_composer_lock(contents: &str) -> CoreResult<Vec<Value>> {
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let Some(root) = root.as_ref() else {
        return Ok(Vec::new());
    };
    if node_kind(Some(root)) != Some("object") {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let packages = member(Some(root), "packages")?.and_then(|entry| entry.get("value").cloned());
    declarations.extend(packages_from(packages.as_ref(), false));
    let packages_dev =
        member(Some(root), "packages-dev")?.and_then(|entry| entry.get("value").cloned());
    declarations.extend(packages_from(packages_dev.as_ref(), true));
    let platform = member(Some(root), "platform")?.and_then(|entry| entry.get("value").cloned());
    let platform_php =
        member(platform.as_ref(), "php")?.and_then(|entry| entry.get("value").cloned());
    if let Some((value, line)) = literal_version(platform_php.as_ref()) {
        declarations.push(json!({"kind": "platform-php", "value": value, "line": line}));
    }
    Ok(declarations)
}

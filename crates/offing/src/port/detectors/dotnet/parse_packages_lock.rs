//! Port of `src/detectors/dotnet/parse-packages-lock.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::CoreResult;
use serde_json::{Value, json};

fn member_string(node: &Value, key: &str) -> CoreResult<Option<(String, Value)>> {
    let Some(entry) = member(Some(node), key)? else {
        return Ok(None);
    };
    let Some(value) = entry.get("value") else {
        return Ok(None);
    };
    if value.get("kind").and_then(Value::as_str) != Some("string") {
        return Ok(None);
    }
    let text = value
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    Ok(Some((text, value.clone())))
}

pub fn parse_packages_lock(contents: &str) -> CoreResult<Vec<Value>> {
    let options = json!({"comments": true});
    let Some(root) = read_json_lines(contents, &options)? else {
        return Ok(Vec::new());
    };
    let Some(dependencies) = member(Some(&root), "dependencies")? else {
        return Ok(Vec::new());
    };
    let Some(dependencies) = dependencies.get("value") else {
        return Ok(Vec::new());
    };
    if dependencies.get("kind").and_then(Value::as_str) != Some("object") {
        return Ok(Vec::new());
    }
    let Some(frameworks) = dependencies.get("members").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut packages = Vec::new();
    for framework in frameworks {
        let Some(framework_key) = framework.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(framework_value) = framework.get("value") else {
            continue;
        };
        if framework_value.get("kind").and_then(Value::as_str) != Some("object") {
            continue;
        }
        let Some(entries) = framework_value.get("members").and_then(Value::as_array) else {
            continue;
        };
        for entry in entries {
            let Some(name) = entry.get("key").and_then(Value::as_str) else {
                continue;
            };
            let Some(value) = entry.get("value") else {
                continue;
            };
            let Some((package_type, _)) = member_string(value, "type")? else {
                continue;
            };
            let Some((resolved, resolved_node)) = member_string(value, "resolved")? else {
                continue;
            };
            if package_type != "Direct" || resolved.is_empty() {
                continue;
            }
            packages.push(json!({
                "name": name,
                "version": resolved,
                "framework": framework_key,
                "line": resolved_node.get("line").cloned().unwrap_or(json!(1)),
            }));
        }
    }
    Ok(packages)
}

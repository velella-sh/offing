//! Port of `src/detectors/swift/parse-package-resolved.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::CoreResult;
use serde_json::{Map, Value, json};

pub use crate::port::detectors::json_lines::MAXIMUM_INPUT_BYTES;

pub fn parse_package_resolved(contents: &str) -> CoreResult<Vec<Value>> {
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let pins = member(root.as_ref(), "pins")?.and_then(|entry| entry.get("value").cloned());
    let Some(pins) = pins else {
        return Ok(Vec::new());
    };
    if pins.get("kind").and_then(Value::as_str) != Some("array") {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for pin in pins
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if pin.get("kind").and_then(Value::as_str) != Some("object") {
            continue;
        }
        let identity_node =
            member(Some(pin), "identity")?.and_then(|entry| entry.get("value").cloned());
        let state = member(Some(pin), "state")?.and_then(|entry| entry.get("value").cloned());
        let version_node =
            member(state.as_ref(), "version")?.and_then(|entry| entry.get("value").cloned());
        let Some(identity_node) = identity_node else {
            continue;
        };
        let Some(version_node) = version_node else {
            continue;
        };
        if identity_node.get("kind").and_then(Value::as_str) != Some("string")
            || identity_node.get("value").and_then(Value::as_str) == Some("")
        {
            continue;
        }
        if version_node.get("kind").and_then(Value::as_str) != Some("string")
            || version_node.get("value").and_then(Value::as_str) == Some("")
        {
            continue;
        }
        let location_node =
            member(Some(pin), "location")?.and_then(|entry| entry.get("value").cloned());
        let identity = identity_node
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = version_node
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let mut declaration = Map::new();
        declaration.insert("identity".into(), Value::String(identity.to_owned()));
        declaration.insert("value".into(), Value::String(value.to_owned()));
        if let Some(location) = location_node
            && location.get("kind").and_then(Value::as_str) == Some("string")
        {
            let text = location.get("value").and_then(Value::as_str).unwrap_or("");
            if !text.is_empty() {
                declaration.insert("location".into(), Value::String(text.to_owned()));
            }
        }
        declaration.insert(
            "line".into(),
            version_node.get("line").cloned().unwrap_or(json!(0)),
        );
        declarations.push(Value::Object(declaration));
    }
    Ok(declarations)
}

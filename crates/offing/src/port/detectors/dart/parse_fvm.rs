//! Port of `src/detectors/dart/parse-fvm.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub use crate::port::detectors::json_lines::MAXIMUM_INPUT_BYTES;

static FLUTTER_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("flutter version")
});

fn parse_pinned_version(contents: &str, key: &str) -> CoreResult<Vec<Value>> {
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let Some(root) = root else {
        return Ok(Vec::new());
    };
    if root.get("kind").and_then(Value::as_str) != Some("object") {
        return Ok(Vec::new());
    }
    let Some(version) = member(Some(&root), key)?.and_then(|entry| entry.get("value").cloned())
    else {
        return Ok(Vec::new());
    };
    if version.get("kind").and_then(Value::as_str) != Some("string") {
        return Ok(Vec::new());
    }
    let text = version.get("value").and_then(Value::as_str).unwrap_or("");
    if !FLUTTER_VERSION.is_match(text) {
        return Ok(Vec::new());
    }
    Ok(vec![
        json!({"value": text, "line": version.get("line").cloned().unwrap_or(json!(0))}),
    ])
}

pub fn parse_fvmrc(contents: &str) -> CoreResult<Vec<Value>> {
    parse_pinned_version(contents, "flutter")
}

pub fn parse_fvm_config_json(contents: &str) -> CoreResult<Vec<Value>> {
    parse_pinned_version(contents, "flutterSdkVersion")
}

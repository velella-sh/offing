//! Port of `src/detectors/dotnet/parse-global-json.ts`.

use super::msbuild_xml::js_trim;
use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::CoreResult;
use serde_json::{Value, json};

pub fn parse_global_json(contents: &str) -> CoreResult<Vec<Value>> {
    let options = json!({"comments": true});
    let root = read_json_lines(contents, &options)?;
    let sdk = member(root.as_ref(), "sdk")?;
    let sdk_value = sdk.as_ref().and_then(|entry| entry.get("value"));
    let version_member = member(sdk_value, "version")?;
    let Some(version) = version_member.as_ref().and_then(|entry| entry.get("value")) else {
        return Ok(Vec::new());
    };
    if version.get("kind").and_then(Value::as_str) != Some("string") {
        return Ok(Vec::new());
    }
    let value = js_trim(version.get("value").and_then(Value::as_str).unwrap_or(""));
    if value.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![json!({
        "value": value,
        "line": version.get("line").cloned().unwrap_or(json!(1)),
    })])
}

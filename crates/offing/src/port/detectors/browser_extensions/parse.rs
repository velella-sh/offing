//! Port of `src/detectors/browser-extensions/parse.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::CoreResult;
use serde_json::{Value, json};

const STYLED_KEYS: [&str; 5] = [
    "action",
    "browser_action",
    "page_action",
    "sidebar_action",
    "options_ui",
];

pub fn parse_browser_extensions(contents: &str) -> CoreResult<Option<Value>> {
    let root = read_json_lines(contents, &json!({"comments": true}))?;
    let declared = member(root.as_ref(), "manifest_version")?;
    let value = declared.as_ref().and_then(|found| found.get("value"));
    let Some(value) = value else {
        return Ok(None);
    };
    if value.get("kind").and_then(Value::as_str) != Some("other") {
        return Ok(None);
    }
    let raw = value.get("raw").and_then(Value::as_str).unwrap_or("");
    if raw != "2" && raw != "3" {
        return Ok(None);
    }

    let mut keys = Vec::new();
    for key in ["browser_action", "page_action"] {
        if let Some(found) = member(root.as_ref(), key)? {
            let line = found.get("keyLine").cloned().unwrap_or(json!(0));
            keys.push(json!({"key": key, "line": line}));
        }
    }
    for parent in STYLED_KEYS {
        let parent_member = member(root.as_ref(), parent)?;
        let parent_value = parent_member.as_ref().and_then(|found| found.get("value"));
        let style = member(parent_value, "browser_style")?;
        let Some(style) = style else {
            continue;
        };
        let style_value = style.get("value");
        if style_value
            .and_then(|v| v.get("kind"))
            .and_then(Value::as_str)
            == Some("boolean")
            && style_value
                .and_then(|v| v.get("value"))
                .and_then(Value::as_bool)
                == Some(true)
        {
            keys.push(json!({"key": "browser_style", "line": style.get("keyLine").cloned().unwrap_or(json!(0))}));
        }
    }

    let mut gecko = false;
    for key in ["browser_specific_settings", "applications"] {
        let parent = member(root.as_ref(), key)?;
        let parent_value = parent.as_ref().and_then(|found| found.get("value"));
        if member(parent_value, "gecko")?.is_some() {
            gecko = true;
            break;
        }
    }
    Ok(Some(json!({
        "version": raw,
        "line": value.get("line").cloned().unwrap_or(json!(0)),
        "keys": keys,
        "gecko": gecko,
    })))
}

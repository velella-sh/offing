//! Port of `src/detectors/deno/parse-tool-versions.ts`.

use crate::port::detectors::deno::parse::{
    MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, exact_version_pin,
};
use crate::port::required::CoreResult;
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use serde_json::{Value, json};

pub fn parse_tool_versions(contents: &str) -> CoreResult<Vec<Value>> {
    let entries = parse_tool_version_entries(
        contents,
        Some(&json!({"maxBytes": MAXIMUM_INPUT_BYTES, "maxLine": MAXIMUM_LINE_LENGTH})),
    )?;
    let mut declarations = Vec::new();
    for entry in entries {
        let tool = entry.get("tool").and_then(Value::as_str).unwrap_or("");
        let kind = match tool {
            "deno" => "deno-runtime",
            "bun" => "bun-runtime",
            _ => continue,
        };
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let versions: Vec<&str> = entry
            .get("versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let mut pinned = Vec::new();
        let mut valid = true;
        for version in versions {
            match exact_version_pin(version)? {
                Some(v) => pinned.push(v),
                None => {
                    valid = false;
                    break;
                }
            }
        }
        if !valid {
            continue;
        }
        for version in pinned {
            declarations.push(json!({
                "kind": kind,
                "value": version,
                "line": line,
            }));
        }
    }
    Ok(declarations)
}

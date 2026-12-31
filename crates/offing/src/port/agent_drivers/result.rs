//! Port of `src/agent-drivers/result.ts`.

use crate::port::offing_error::{PortError, PortResult, node_fs_error};
use serde_json::Value;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

pub fn record(value: &Value) -> Option<&serde_json::Map<String, Value>> {
    value.as_object()
}

pub fn number_or_null(value: &Value, integer: bool) -> Option<f64> {
    let number = value.as_f64()?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }
    if integer && (number.fract() != 0.0 || number.abs() > 9_007_199_254_740_991.0) {
        return None;
    }
    Some(number)
}

pub fn nullable_metric(value: &Value, integer: bool) -> bool {
    value.is_null() || number_or_null(value, integer).is_some()
}

pub fn status(value: &Value) -> bool {
    matches!(
        value.as_str(),
        Some("completed" | "failed" | "blocked" | "timed-out")
    )
}

pub fn exact_keys(value: &serde_json::Map<String, Value>, keys: &[String]) -> bool {
    value.len() == keys.len() && keys.iter().all(|key| value.contains_key(key))
}

fn valid_usage(value: &Value) -> bool {
    let Some(usage) = record(value) else {
        return false;
    };
    let keys = ["inputTokens", "outputTokens", "costUsd"];
    exact_keys(
        usage,
        &keys
            .iter()
            .map(|key| (*key).to_string())
            .collect::<Vec<_>>(),
    ) && nullable_metric(usage.get("inputTokens").unwrap_or(&Value::Null), true)
        && nullable_metric(usage.get("outputTokens").unwrap_or(&Value::Null), true)
        && nullable_metric(usage.get("costUsd").unwrap_or(&Value::Null), false)
        && usage.contains_key("inputTokens")
        && usage.contains_key("outputTokens")
        && usage.contains_key("costUsd")
}

fn valid_driver(value: &Value) -> bool {
    let Some(driver) = record(value) else {
        return false;
    };
    let keys = ["name", "version"];
    if !exact_keys(
        driver,
        &keys
            .iter()
            .map(|key| (*key).to_string())
            .collect::<Vec<_>>(),
    ) {
        return false;
    }
    let name = driver.get("name").and_then(Value::as_str);
    let version = driver.get("version");
    name.is_some_and(|name| !name.trim().is_empty())
        && match version {
            Some(Value::Null) => true,
            Some(Value::String(version)) => !version.trim().is_empty(),
            _ => false,
        }
}

pub fn valid_path(value: &Value) -> bool {
    let Some(value) = value.as_str() else {
        return false;
    };
    if value.contains(['\\', ':', '\0']) {
        return false;
    }
    value.split('/').all(|part| {
        !part.is_empty() && part != "." && part != ".." && part.to_lowercase() != ".git"
    })
}

pub fn valid_paths(value: &Value) -> bool {
    let Some(items) = value.as_array() else {
        return false;
    };
    if !items.iter().all(valid_path) {
        return false;
    }
    let mut seen = HashSet::new();
    items
        .iter()
        .all(|item| seen.insert(item.as_str().unwrap_or("").to_string()))
}

fn valid_usage_keys_present(usage: &serde_json::Map<String, Value>) -> bool {
    ["inputTokens", "outputTokens", "costUsd"]
        .iter()
        .all(|key| usage.contains_key(*key))
}

fn is_agent_result(value: &Value) -> bool {
    let Some(result) = record(value) else {
        return false;
    };
    let keys = [
        "schemaVersion",
        "status",
        "summary",
        "filesTouched",
        "turns",
        "usage",
        "driver",
    ];
    if !exact_keys(
        result,
        &keys
            .iter()
            .map(|key| (*key).to_string())
            .collect::<Vec<_>>(),
    ) {
        return false;
    }
    if result.get("schemaVersion").and_then(Value::as_str) != Some("offing.agent-run.v1") {
        return false;
    }
    if !status(result.get("status").unwrap_or(&Value::Null)) {
        return false;
    }
    if !result.get("summary").is_some_and(Value::is_string) {
        return false;
    }
    if !result.get("filesTouched").is_some_and(valid_paths) {
        return false;
    }
    if !nullable_metric(result.get("turns").unwrap_or(&Value::Null), true) {
        return false;
    }
    if !result.get("usage").is_some_and(valid_usage) {
        return false;
    }
    if !result.get("driver").is_some_and(valid_driver) {
        return false;
    }
    let usage = result.get("usage").and_then(record).unwrap();
    valid_usage_keys_present(usage)
}

pub fn checked_result(value: &Value) -> PortResult<Value> {
    if !is_agent_result(value) {
        return Err(PortError::plain("Invalid offing.agent-run.v1 result."));
    }
    Ok(value.clone())
}

pub fn read_json_file(path: &str, limit: f64) -> PortResult<Value> {
    let metadata = std::fs::symlink_metadata(path);
    match &metadata {
        Ok(info) if info.file_type().is_symlink() => {
            return Err(PortError {
                name: "Error".into(),
                message: format!("ELOOP: too many symbolic links encountered, open '{path}'"),
                code: Some("ELOOP".into()),
            });
        }
        Ok(_) => {}
        Err(error) => return Err(node_fs_error(error, "open", path)),
    }
    let mut file = File::open(path).map_err(|error| node_fs_error(&error, "open", path))?;
    let info = file
        .metadata()
        .map_err(|error| node_fs_error(&error, "fstat", path))?;
    if !info.is_file() || info.len() as f64 > limit {
        return Err(PortError::plain("Expected a bounded regular JSON file."));
    }
    let mut buffer = Vec::with_capacity(info.len() as usize);
    file.read_to_end(&mut buffer)
        .map_err(|error| node_fs_error(&error, "read", path))?;
    let text = String::from_utf8(buffer)
        .map_err(|_| PortError::plain("Expected a bounded regular JSON file."))?;
    serde_json::from_str(&text).map_err(|error| PortError {
        name: "SyntaxError".into(),
        message: error.to_string(),
        code: None,
    })
}

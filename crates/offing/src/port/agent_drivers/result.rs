//! Port of `src/agent-drivers/result.ts`.

use crate::port::offing_error::{
    PortError, PortResult, js_json_parse, js_non_finite_text, js_trim, node_fs_error,
};
use serde_json::Value;
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Read;

#[cfg(all(
    unix,
    any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
const O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
const O_NONBLOCK: i32 = 0x0004;
#[cfg(all(unix, any(target_os = "linux", target_os = "android")))]
const O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(unix, any(target_os = "linux", target_os = "android")))]
const O_NONBLOCK: i32 = 0o4000;

pub fn is_record(value: &Value) -> bool {
    record(value).is_some()
}

pub fn record(value: &Value) -> Option<&serde_json::Map<String, Value>> {
    value
        .as_object()
        .filter(|_| js_non_finite_text(value).is_none())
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
    name.is_some_and(|name| !js_trim(name).is_empty())
        && match version {
            Some(Value::Null) => true,
            Some(Value::String(version)) => !js_trim(version).is_empty(),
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
    #[cfg(windows)]
    if std::fs::metadata(path).is_ok_and(|info| info.is_dir()) {
        return Err(PortError::plain("Expected a bounded regular JSON file."));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(O_NOFOLLOW | O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| node_fs_error(&error, "open", path))?;
    let info = file
        .metadata()
        .map_err(|error| node_fs_error(&error, "fstat", path))?;
    if !info.is_file() || info.len() as f64 > limit {
        return Err(PortError::plain("Expected a bounded regular JSON file."));
    }
    let mut buffer = vec![0u8; info.len() as usize];
    let bytes_read = file
        .read(&mut buffer)
        .map_err(|error| node_fs_error(&error, "read", path))?;
    let text = String::from_utf8_lossy(&buffer[..bytes_read]);
    js_json_parse(&text)
}

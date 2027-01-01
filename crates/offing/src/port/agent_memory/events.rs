//! Port of `src/agent-memory/events.ts`.

use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

/// Identifies the schema a recorded agent event conforms to (`schemas/agent-event.v1.schema.json`).
pub const AGENT_EVENT_SCHEMA_VERSION: &str = "offing.agent-event.v1";

pub const AGENT_OUTCOMES: [&str; 5] = ["rejected", "passed", "no-data", "unsupported", "error"];

const KEYS: [&str; 10] = [
    "schemaVersion",
    "eventId",
    "projectId",
    "sessionId",
    "changeId",
    "action",
    "dependency",
    "at",
    "outcome",
    "dataVersion",
];

static ID_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_.:@/-]{1,200}$").expect("valid id pattern"));
static HEX_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9a-f]{64}$").expect("valid hex pattern"));
static AT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?Z$")
        .expect("valid timestamp pattern")
});

/// `sha256(JSON.stringify(parts)).hex`, matching the TypeScript digest.
pub fn digest<S: AsRef<str>>(parts: &[S]) -> String {
    let strings: Vec<&str> = parts.iter().map(AsRef::as_ref).collect();
    let serialized = serde_json::to_string(&strings).unwrap_or_else(|_| "[]".to_owned());
    sha256_hex(&serialized)
}

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `sha256(JSON.stringify(value)).hex`, for a value such as an array of rule fields.
pub fn digest_json(value: &Value) -> String {
    let serialized = serde_json::to_string(value).unwrap_or_else(|_| "null".to_owned());
    sha256_hex(&serialized)
}

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

pub fn matches_id(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| ID_PATTERN.is_match(text))
}

pub fn matches_hex(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| HEX_PATTERN.is_match(text))
}

/// An edit has an outcome, a rejection names its rule, and a session end has neither.
pub fn valid_dependency(value: Option<&Value>) -> bool {
    let Some(value) = value else {
        return true;
    };
    let Some(object) = value.as_object() else {
        return false;
    };
    if object.keys().any(|key| key != "ruleId" && key != "verdict") {
        return false;
    }
    matches_id(object.get("ruleId"))
        && (object.get("verdict").is_none() || matches_hex(object.get("verdict")))
}

pub fn valid_action(event: &Value) -> bool {
    let Some(object) = event.as_object() else {
        return false;
    };
    let action = object.get("action").and_then(Value::as_str);
    if action == Some("session-end") {
        return !object.contains_key("outcome") && !object.contains_key("dependency");
    }
    if action != Some("edit") {
        return false;
    }
    let outcome = object.get("outcome").and_then(Value::as_str);
    if !outcome.is_some_and(|value| AGENT_OUTCOMES.contains(&value)) {
        return false;
    }
    outcome != Some("rejected") || object.contains_key("dependency")
}

pub fn is_agent_event(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    if object.keys().any(|key| !KEYS.contains(&key.as_str())) {
        return false;
    }
    if object.get("schemaVersion").and_then(Value::as_str) != Some(AGENT_EVENT_SCHEMA_VERSION) {
        return false;
    }
    if !matches_id(object.get("eventId"))
        || !matches_id(object.get("sessionId"))
        || !matches_id(object.get("dataVersion"))
    {
        return false;
    }
    if !matches_hex(object.get("projectId")) {
        return false;
    }
    if object.contains_key("changeId") && !matches_id(object.get("changeId")) {
        return false;
    }
    let at_ok = object
        .get("at")
        .and_then(Value::as_str)
        .is_some_and(|text| AT_PATTERN.is_match(text));
    if !at_ok {
        return false;
    }
    valid_dependency(object.get("dependency")) && valid_action(value)
}

/// `Date.parse` for the UTC timestamps the event and cache schemas use.
pub fn parse_js_time_ms(text: &str) -> Option<i64> {
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(text) {
        return Some(parsed.timestamp_millis());
    }
    if let Ok(date) = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis());
    }
    None
}

/// `Date.prototype.toISOString`, always with milliseconds and a trailing `Z`.
pub fn format_iso_time(ms: i64) -> String {
    match chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ms) {
        Some(time) => time.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
        None => "Invalid Date".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn formats_and_parses_iso_timestamps() {
        assert_eq!(format_iso_time(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            format_iso_time(parse_js_time_ms("2026-12-29T10:00:00.000Z").unwrap()),
            "2026-12-29T10:00:00.000Z"
        );
        assert_eq!(parse_js_time_ms("2026-12-29 10:00"), None);
    }

    #[test]
    fn validates_the_runtime_event_shape() {
        let event = json!({
            "schemaVersion": "offing.agent-event.v1",
            "eventId": "e-1",
            "projectId": "0".repeat(64),
            "sessionId": "session-1",
            "action": "edit",
            "outcome": "passed",
            "at": "2026-12-29T10:00:00.000Z",
            "dataVersion": "bundled"
        });
        assert!(is_agent_event(&event));
        let mut rejected = event.clone();
        rejected["outcome"] = json!("rejected");
        assert!(!is_agent_event(&rejected));
        rejected["dependency"] = json!({"ruleId": "x"});
        assert!(is_agent_event(&rejected));
        let mut extra = event.clone();
        extra["transcript"] = json!("raw");
        assert!(!is_agent_event(&extra));
    }
}

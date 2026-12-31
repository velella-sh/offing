//! Port of `src/autopilot/limits/config.ts`.

use crate::port::offing_error::{PortError, PortResult};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

pub const AUTOPILOT_DRIVERS: [&str; 6] =
    ["replay", "command", "claude", "codex", "gemini", "aider"];
const LIMIT_KEYS: [&str; 4] = ["wallTimeMs", "turns", "tokens", "costCents"];
const DEFAULT_RUN: (f64, f64, f64, f64) = (300_000.0, 3.0, 30_000.0, 100.0);
const DEFAULT_TURN: (f64, f64, f64, f64) = (120_000.0, 1.0, 10_000.0, 50.0);

fn env_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").unwrap())
}

fn non_whitespace_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\S").unwrap())
}

pub fn is_autopilot_path(path: &str) -> bool {
    if !non_whitespace_pattern().is_match(path) {
        return false;
    }
    if path.contains([':', '\\']) {
        return false;
    }
    if path.chars().any(|character| (character as u32) < 32) {
        return false;
    }
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn invalid(location: &str) -> PortError {
    PortError::plain(format!("Invalid autopilot configuration at {location}."))
}

fn section<'a>(
    value: Option<&'a Value>,
    keys: &[&str],
    location: &str,
) -> PortResult<Option<&'a Map<String, Value>>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(object) = value.as_object() else {
        return Err(invalid(location));
    };
    if object.keys().any(|key| !keys.contains(&key.as_str())) {
        return Err(invalid(location));
    }
    Ok(Some(object))
}

fn limit(
    value: Option<&Value>,
    default_value: f64,
    max: f64,
    location: &str,
    min: f64,
) -> PortResult<f64> {
    let Some(value) = value else {
        return Ok(default_value);
    };
    let number = value
        .as_f64()
        .filter(|number| number.is_finite() && number.fract() == 0.0);
    match number {
        Some(number) if number >= min && number <= max => Ok(number),
        _ => Err(invalid(location)),
    }
}

fn limits(
    value: Option<&Value>,
    defaults: (f64, f64, f64, f64),
    location: &str,
) -> PortResult<Value> {
    let fields = section(value, &LIMIT_KEYS, location)?;
    let field = |name: &str| fields.and_then(|object| object.get(name));
    Ok(json!({
        "wallTimeMs": limit(field("wallTimeMs"), defaults.0, 2_147_483_647.0, &format!("{location}.wallTimeMs"), 1.0)?,
        "turns": limit(field("turns"), defaults.1, 1_000.0, &format!("{location}.turns"), 1.0)?,
        "tokens": limit(field("tokens"), defaults.2, 1_000_000_000.0, &format!("{location}.tokens"), 1.0)?,
        "costCents": limit(field("costCents"), defaults.3, 1_000_000.0, &format!("{location}.costCents"), 0.0)?,
    }))
}

fn list(
    value: Option<&Value>,
    valid: impl Fn(&str) -> bool,
    location: &str,
) -> PortResult<Vec<String>> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Err(invalid(location));
    };
    let mut output = Vec::with_capacity(items.len());
    for entry in items {
        let Some(text) = entry.as_str() else {
            return Err(invalid(location));
        };
        if !valid(text) {
            return Err(invalid(location));
        }
        output.push(text.to_string());
    }
    Ok(output)
}

fn test_commands(value: Option<&Value>) -> PortResult<Vec<Value>> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let Some(items) = value.as_array() else {
        return Err(invalid("autopilot.tests"));
    };
    let mut output = Vec::with_capacity(items.len());
    for command in items {
        let Some(entries) = command.as_array() else {
            return Err(invalid("autopilot.tests"));
        };
        let mut arguments = Vec::with_capacity(entries.len());
        for entry in entries {
            let Some(text) = entry.as_str() else {
                return Err(invalid("autopilot.tests"));
            };
            if !non_whitespace_pattern().is_match(text) || text.contains('\0') {
                return Err(invalid("autopilot.tests"));
            }
            arguments.push(Value::String(text.to_string()));
        }
        if arguments.is_empty() {
            return Err(invalid("autopilot.tests"));
        }
        output.push(Value::Array(arguments));
    }
    Ok(output)
}

pub fn parse_autopilot_config(value: &Value) -> PortResult<Value> {
    let fields = section(
        Some(value),
        &[
            "driver",
            "budget",
            "allowedPaths",
            "deniedPaths",
            "tests",
            "testRuntime",
            "secretEnv",
        ],
        "autopilot",
    )?;
    let budget = section(
        fields.and_then(|object| object.get("budget")),
        &["run", "turn"],
        "autopilot.budget",
    )?;
    let driver = match fields.and_then(|object| object.get("driver")) {
        None => "replay",
        Some(Value::String(driver)) if AUTOPILOT_DRIVERS.contains(&driver.as_str()) => {
            driver.as_str()
        }
        Some(_) => return Err(invalid("autopilot.driver")),
    };
    if let Some(runtime) = fields.and_then(|object| object.get("testRuntime"))
        && runtime.as_str() != Some("container")
    {
        return Err(invalid("autopilot.testRuntime"));
    }
    let run = limits(
        budget.and_then(|object| object.get("run")),
        DEFAULT_RUN,
        "autopilot.budget.run",
    )?;
    let turn = limits(
        budget.and_then(|object| object.get("turn")),
        DEFAULT_TURN,
        "autopilot.budget.turn",
    )?;
    let mut output = Map::new();
    output.insert("driver".into(), Value::String(driver.into()));
    output.insert("budget".into(), json!({ "run": run, "turn": turn }));
    if let Some(allowed) = fields.and_then(|object| object.get("allowedPaths")) {
        let values = list(Some(allowed), is_autopilot_path, "autopilot.allowedPaths")?;
        output.insert(
            "allowedPaths".into(),
            Value::Array(values.into_iter().map(Value::String).collect()),
        );
    }
    let denied = match fields.and_then(|object| object.get("deniedPaths")) {
        None => Vec::new(),
        Some(value) => list(Some(value), is_autopilot_path, "autopilot.deniedPaths")?,
    };
    output.insert(
        "deniedPaths".into(),
        Value::Array(denied.into_iter().map(Value::String).collect()),
    );
    let tests = test_commands(fields.and_then(|object| object.get("tests")))?;
    output.insert("tests".into(), Value::Array(tests));
    if let Some(runtime) = fields.and_then(|object| object.get("testRuntime")) {
        output.insert("testRuntime".into(), runtime.clone());
    }
    let secret_env = match fields.and_then(|object| object.get("secretEnv")) {
        None => Vec::new(),
        Some(value) => list(
            Some(value),
            |name| env_pattern().is_match(name),
            "autopilot.secretEnv",
        )?,
    };
    output.insert(
        "secretEnv".into(),
        Value::Array(secret_env.into_iter().map(Value::String).collect()),
    );
    Ok(Value::Object(output))
}

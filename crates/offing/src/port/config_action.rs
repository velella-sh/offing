//! Port of `src/config-action.ts`.

use crate::port::offing_error::{js_non_finite_text, js_number_to_string, js_trim};
use serde_json::{Map, Value};

pub enum Kind {
    Boolean,
    Count,
    Text,
    List,
    OneOf(&'static [&'static str]),
}

pub const ACTION_SETTINGS: [(&str, Kind); 23] = [
    ("fail-within", Kind::Count),
    ("min-support-days", Kind::Count),
    ("baseline-warn-days", Kind::Count),
    ("on-expired", Kind::OneOf(&["resurface", "fail"])),
    ("annotations", Kind::OneOf(&["changed", "all", "none"])),
    ("show-all", Kind::Boolean),
    ("forecast", Kind::Boolean),
    ("forecast-months", Kind::Count),
    ("upload-badge", Kind::Boolean),
    ("tracking-issue", Kind::Boolean),
    ("commands", Kind::Boolean),
    ("upgrade-command", Kind::Boolean),
    ("fix-pr-labels", Kind::List),
    ("fix-runtime", Kind::OneOf(&["node", "python", "go"])),
    ("suggest-fixes", Kind::Boolean),
    ("agent-authors", Kind::List),
    ("verify-agent-committers", Kind::Boolean),
    ("agent-review", Kind::Boolean),
    ("review-event", Kind::OneOf(&["comment", "request-changes"])),
    ("agent", Kind::OneOf(&["claude", "replay"])),
    ("agent-key-secret", Kind::Text),
    ("autopilot-recording", Kind::Text),
    ("autopilot-open-red", Kind::Boolean),
];

fn kind_for(name: &str) -> Option<&'static Kind> {
    ACTION_SETTINGS
        .iter()
        .find(|(setting, _)| *setting == name)
        .map(|(_, kind)| kind)
}

pub fn text(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !js_trim(text).is_empty())
}

pub fn read(kind: &Kind, value: &Value) -> Option<String> {
    match kind {
        Kind::Boolean => value.as_bool().map(|value| value.to_string()),
        Kind::Count => {
            let number = value.as_f64()?;
            if number.fract() != 0.0 || number.abs() > 9_007_199_254_740_991.0 || number < 0.0 {
                return None;
            }
            Some(js_number_to_string(number))
        }
        Kind::List => {
            if let Some(items) = value.as_array() {
                if !items.iter().all(text) {
                    return None;
                }
                return Some(
                    items
                        .iter()
                        .map(|item| item.as_str().unwrap_or(""))
                        .collect::<Vec<_>>()
                        .join(","),
                );
            }
            text(value).then(|| value.as_str().unwrap_or("").to_string())
        }
        Kind::Text => text(value).then(|| value.as_str().unwrap_or("").to_string()),
        Kind::OneOf(options) => {
            if !text(value) {
                return None;
            }
            let value = value.as_str()?;
            options.contains(&value).then(|| value.to_string())
        }
    }
}

fn expected_for(kind: &Kind) -> String {
    match kind {
        Kind::Boolean => "true or false".into(),
        Kind::Count => "a whole number".into(),
        Kind::Text => "text".into(),
        Kind::List => "text or a list of text".into(),
        Kind::OneOf(options) => format!("one of {}", options.join(", ")),
    }
}

/// Validates the `action` object of .offing.json and returns each setting as a string.
pub fn parse_action_settings(value: &Value) -> Result<Map<String, Value>, String> {
    let Some(settings) = value
        .as_object()
        .filter(|_| js_non_finite_text(value).is_none())
    else {
        return Err("expected an object.".into());
    };
    let mut output = Map::new();
    for (name, raw) in settings {
        let Some(kind) = kind_for(name) else {
            return Err(format!("unknown setting \"{name}\"."));
        };
        let expected = expected_for(kind);
        let Some(converted) = read(kind, raw) else {
            return Err(format!("\"{name}\" needs {expected}."));
        };
        output.insert(name.clone(), Value::String(converted));
    }
    Ok(output)
}

/// The `action` key of .offing.json: absent stays absent, present wraps the settings under `action`.
pub fn parse_action_key(value: Option<&Value>) -> Result<Map<String, Value>, String> {
    match value {
        None => Ok(Map::new()),
        Some(value) => {
            let settings = parse_action_settings(value)?;
            let mut output = Map::new();
            output.insert("action".into(), Value::Object(settings));
            Ok(output)
        }
    }
}

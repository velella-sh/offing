//! Port of `src/cooldown.ts`.

use serde_json::Value;

use crate::port::config::load_config;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::runtime_lines::runtime_schedule;

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    JsError::new("EbbError", error.message).with_code(error.code.as_str())
}

fn add_days(date: &str, days: f64) -> CoreResult<String> {
    velella_ebb::forecast::add_days(date, days).map_err(ebb_error)
}

/// ```typescript
/// cooldownDays(root: string): Promise<number>
/// ```
pub fn cooldown_days(root: &str) -> CoreResult<f64> {
    let config = load_config(Some(root)).map_err(|error| {
        let converted = JsError::new(&error.name, error.message);
        match error.code {
            Some(code) => converted.with_code(code),
            None => converted,
        }
    })?;
    Ok(config
        .and_then(|value| value.get("cooldown").and_then(Value::as_f64))
        .unwrap_or(0.0))
}

/// ```typescript
/// cooldownReason(label: string, released: string | undefined, day: string, days: number): string | undefined
/// ```
pub fn cooldown_reason(
    label: &str,
    released: Option<&str>,
    day: &str,
    days: f64,
) -> CoreResult<Option<String>> {
    if days == 0.0 {
        return Ok(None);
    }
    let Some(released) = released else {
        return Ok(Some(format!(
            "{label} is not selected: Ebb records no release date for it (cooldown: {} days).",
            js_number(days)
        )));
    };
    if add_days(released, days)?.as_str() > day {
        return Ok(Some(format!(
            "{label} is not selected: it was released on {released}, less than {} days before {day} (cooldown).",
            js_number(days)
        )));
    }
    Ok(None)
}

/// ```typescript
/// lineReleaseDate(runtime: string, version: string, day: string): Promise<string | undefined>
/// ```
pub fn line_release_date(runtime: &str, version: &str, day: &str) -> CoreResult<Option<String>> {
    let key = if runtime == "node" || runtime == "nodejs" {
        "node"
    } else if runtime == "python" {
        "python"
    } else {
        return Ok(None);
    };
    let normalized = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version);
    let schedule = runtime_schedule(&Value::String(key.into()), day)?;
    let start = schedule
        .get("lines")
        .and_then(Value::as_array)
        .and_then(|lines| {
            lines.iter().find_map(|entry| {
                (entry.get("line").and_then(Value::as_str) == Some(normalized))
                    .then(|| {
                        entry
                            .get("start")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .flatten()
            })
        });
    Ok(start)
}

/// ```typescript
/// undatedReason(root: string, label: string): Promise<string | undefined>
/// ```
pub fn undated_reason(root: &str, label: &str) -> CoreResult<Option<String>> {
    cooldown_reason(label, None, "", cooldown_days(root)?)
}

/// ```typescript
/// unpickedReason(root: string, label: string): Promise<string | undefined>
/// ```
pub fn unpicked_reason(root: &str, label: &str) -> CoreResult<Option<String>> {
    let days = cooldown_days(root)?;
    Ok(if days == 0.0 {
        None
    } else {
        Some(format!(
            "{label} is not selected: Offing cannot check its release date (cooldown: {} days).",
            js_number(days)
        ))
    })
}

/// ```typescript
/// cooldownNote(days: number, day: string): string
/// ```
pub fn cooldown_note(days: f64, day: &str) -> CoreResult<String> {
    Ok(format!(
        "Cooldown: every version this change selects has an Ebb release date at least {} days before {day}.",
        js_number(days)
    ))
}

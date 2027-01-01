//! Port of `src/autopilot/state.ts`.

use serde_json::Value;

use crate::port::required::{CoreResult, JsError};

pub const AUTOPILOT_COMMITTER: (&str, &str) = ("Offing", "offing@example.invalid");

fn transitions(state: &str) -> Option<&'static [&'static str]> {
    Some(match state {
        "scan" => &["plan", "stopped"],
        "plan" => &["baseline-tests", "agent-turn", "stopped"],
        "baseline-tests" => &["codemods", "stopped"],
        "codemods" => &["agent-turn", "tests", "stopped"],
        "agent-turn" => &["tests", "stopped"],
        "tests" => &["verify", "agent-turn", "stopped"],
        "verify" => &["agent-turn", "done", "stopped"],
        "done" => &[],
        "stopped" => &["tests"],
        _ => return None,
    })
}

/// ```typescript
/// startRun(mode: AutopilotRun["mode"]): AutopilotRun
/// ```
pub fn start_run(mode: &Value) -> CoreResult<Value> {
    let mode = mode
        .as_str()
        .ok_or_else(|| JsError::type_error("autopilot mode must be a string"))?;
    Ok(serde_json::json!({
        "schemaVersion": "offing.autopilot-run.v1",
        "mode": mode,
        "state": "scan",
        "transitions": ["scan"],
    }))
}

/// ```typescript
/// advanceRun(run: AutopilotRun, state: Exclude<State, "stopped"> | { stop: string }): void
/// ```
pub fn advance_run(run: &mut Value, state: &Value) -> CoreResult<()> {
    let current = run
        .get("state")
        .and_then(Value::as_str)
        .ok_or_else(|| JsError::type_error("autopilot run must have a state"))?
        .to_owned();
    let (next, stop_reason) = match state {
        Value::String(next) => (next.clone(), None),
        Value::Object(object) => ("stopped".to_owned(), object.get("stop").cloned()),
        _ => return Err(JsError::type_error("invalid autopilot state")),
    };
    let allowed = transitions(&current).ok_or_else(|| {
        JsError::type_error(format!(
            "Invalid Autopilot transition: {current} to {next}."
        ))
    })?;
    if !allowed.contains(&next.as_str()) {
        return Err(JsError::error(format!(
            "Invalid Autopilot transition: {current} to {next}."
        )));
    }
    let object = run
        .as_object_mut()
        .ok_or_else(|| JsError::type_error("autopilot run must be an object"))?;
    object.insert("state".into(), Value::String(next.clone()));
    object
        .get_mut("transitions")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| JsError::type_error("autopilot run must have transitions"))?
        .push(Value::String(next));
    if let Some(reason) = stop_reason {
        object.insert("stopReason".into(), reason);
    } else {
        object.remove("stopReason");
    }
    Ok(())
}

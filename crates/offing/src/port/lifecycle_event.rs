//! Port of `src/lifecycle-event.ts`.

use crate::port::required::CoreResult;
use serde_json::Value;

fn event_text(event: &Value) -> Option<&str> {
    event.as_str()
}

/// A support-phase milestone alone does not say the component is out of support.
pub fn is_support_phase_milestone(event: &Value) -> CoreResult<bool> {
    Ok(matches!(
        event_text(event),
        Some("end-of-active-support" | "end-of-extended-support")
    ))
}

/// Whether the rule describes component impact rather than source usage or a support phase.
pub fn is_component_impact_rule(rule: &Value) -> CoreResult<bool> {
    let event = rule.get("event").cloned().unwrap_or(Value::Null);
    if is_support_phase_milestone(&event)? {
        return Ok(false);
    }
    let scope = rule
        .get("usageScope")
        .and_then(Value::as_str)
        .or_else(|| rule.pointer("/x-usage/scope").and_then(Value::as_str));
    Ok(scope != Some("source"))
}

/// Preserve the published report categories when Ebb names a more specific support phase.
pub fn report_lifecycle_event(event: &Value) -> CoreResult<Value> {
    let value = match event_text(event) {
        Some("end-of-active-support" | "end-of-extended-support") => "end-of-support",
        Some(other) => other,
        None => return Ok(event.clone()),
    };
    Ok(Value::String(value.to_owned()))
}

/// String form used by sibling core modules.
pub fn report_lifecycle_event_text(event: &str) -> String {
    match event {
        "end-of-active-support" | "end-of-extended-support" => "end-of-support".to_owned(),
        other => other.to_owned(),
    }
}

//! Port of `src/agent-memory/index.ts`.

use crate::port::ebb_data::get_active_data;
use crate::port::offing_error::{PortError, PortResult};
use serde_json::{Map, Value};
use std::collections::HashSet;

use super::events::{AGENT_EVENT_SCHEMA_VERSION, digest, format_iso_time, is_record, matches_id};
use super::pending::{HookScan, settle_rejections};
use super::store::{StoreOptions, append_event, is_memory_enabled, project_id};
use super::suggestions::current_verdicts;

/// What one hook run decided about one edit.
pub struct HookObservation {
    pub root: String,
    pub outcome: String,
    pub findings: Vec<Value>,
    /// Absent before a write and when no scan finished; only a finished scan can show a fix.
    pub scan: Option<HookScan>,
}

pub struct Correlation {
    pub session_id: String,
    pub change_id: String,
}

pub fn text(value: &Value) -> Option<String> {
    if !matches_id(Some(value)) {
        return None;
    }
    value.as_str().map(str::to_owned)
}

/// The session and change a host payload names; hosts spell the session differently.
pub fn correlation(payload: &Value) -> Option<Correlation> {
    let event = if is_record(payload) {
        payload
    } else {
        &Value::Null
    };
    let field = |key: &str| text(event.get(key).unwrap_or(&Value::Null));
    let session_id = field("session_id")
        .or_else(|| field("sessionId"))
        .or_else(|| field("conversation_id"))
        .or_else(|| field("taskId"))?;
    let seed = field("tool_use_id")
        .unwrap_or_else(|| serde_json::to_string(payload).unwrap_or_else(|_| "null".to_owned()));
    Some(Correlation {
        session_id,
        change_id: digest(&[seed]),
    })
}

fn base_values(root: &str, options: &StoreOptions) -> PortResult<Map<String, Value>> {
    let active = get_active_data().map_err(|error| PortError::plain(error.message))?;
    let data_version = active
        .info()
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut base = Map::new();
    base.insert(
        "schemaVersion".to_owned(),
        Value::String(AGENT_EVENT_SCHEMA_VERSION.to_owned()),
    );
    base.insert("projectId".to_owned(), Value::String(project_id(root)?));
    base.insert(
        "at".to_owned(),
        Value::String(format_iso_time(options.now_ms())),
    );
    base.insert("dataVersion".to_owned(), Value::String(data_version));
    Ok(base)
}

pub fn event_base(root: &str, options: &StoreOptions) -> PortResult<Value> {
    Ok(Value::Object(base_values(root, options)?))
}

/// Records that a host's session ended, for an opted-in project.
pub fn record_session_end(payload: &Value, root: &str, options: &StoreOptions) -> PortResult<()> {
    let Some(ids) = correlation(payload) else {
        return Ok(());
    };
    let env = options.env_or_process();
    if !is_memory_enabled(root, Some(&env))? {
        return Ok(());
    }
    let base = base_values(root, options)?;
    let at = base
        .get("at")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let event_id = digest(&[ids.session_id.clone(), "session-end".to_owned(), at]);
    let mut event = base;
    event.insert("eventId".to_owned(), Value::String(event_id));
    event.insert("sessionId".to_owned(), Value::String(ids.session_id));
    event.insert("action".to_owned(), Value::String("session-end".to_owned()));
    let _ = append_event(root, &Value::Object(event), options)?;
    Ok(())
}

/// Records a hook outcome for an opted-in project. A payload without a session ID is not recorded, since it
/// cannot show recurrence across independent sessions.
pub fn record_hook_outcome(
    payload: &Value,
    observed: &HookObservation,
    options: &StoreOptions,
) -> PortResult<()> {
    let env = options.env_or_process();
    let Some(ids) = correlation(payload) else {
        return Ok(());
    };
    if !is_memory_enabled(&observed.root, Some(&env))? {
        return Ok(());
    }
    let mut seen = HashSet::new();
    let mut rule_ids: Vec<String> = Vec::new();
    for finding in &observed.findings {
        if let Some(rule_id) = finding.get("ruleId").and_then(Value::as_str)
            && seen.insert(rule_id.to_owned())
        {
            rule_ids.push(rule_id.to_owned());
        }
    }
    rule_ids.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let verdicts = current_verdicts(&rule_ids)?;
    let fixed = settle_rejections(
        &observed.root,
        &ids.session_id,
        &observed.findings,
        observed.scan.as_ref(),
        options,
    )?;
    let mut base = base_values(&observed.root, options)?;
    base.insert(
        "sessionId".to_owned(),
        Value::String(ids.session_id.clone()),
    );
    base.insert("changeId".to_owned(), Value::String(ids.change_id.clone()));
    base.insert("action".to_owned(), Value::String("edit".to_owned()));

    let mut events: Vec<Value> = Vec::new();
    for rule_id in &rule_ids {
        let verdict = verdicts.get(rule_id).map(|rule| rule.verdict.clone());
        let event_id = digest(&[
            ids.session_id.clone(),
            ids.change_id.clone(),
            rule_id.clone(),
        ]);
        let mut event = base.clone();
        event.insert("eventId".to_owned(), Value::String(event_id));
        event.insert("outcome".to_owned(), Value::String("rejected".to_owned()));
        let mut dependency = Map::new();
        dependency.insert("ruleId".to_owned(), Value::String(rule_id.clone()));
        if let Some(verdict) = verdict {
            dependency.insert("verdict".to_owned(), Value::String(verdict));
        }
        event.insert("dependency".to_owned(), Value::Object(dependency));
        events.push(Value::Object(event));
    }
    for rule_id in fixed {
        let event_id = digest(&[
            ids.session_id.clone(),
            ids.change_id.clone(),
            rule_id.clone(),
            "passed".to_owned(),
        ]);
        let mut event = base.clone();
        event.insert("eventId".to_owned(), Value::String(event_id));
        event.insert("outcome".to_owned(), Value::String("passed".to_owned()));
        let mut dependency = Map::new();
        dependency.insert("ruleId".to_owned(), Value::String(rule_id));
        event.insert("dependency".to_owned(), Value::Object(dependency));
        events.push(Value::Object(event));
    }
    if events.is_empty() {
        let event_id = digest(&[ids.session_id.clone(), ids.change_id.clone()]);
        let mut event = base;
        event.insert("eventId".to_owned(), Value::String(event_id));
        event.insert(
            "outcome".to_owned(),
            Value::String(observed.outcome.clone()),
        );
        events.push(Value::Object(event));
    }
    for event in events {
        let _ = append_event(&observed.root, &event, options)?;
    }
    Ok(())
}

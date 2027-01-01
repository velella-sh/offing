//! Port of `src/agent-hooks/devin.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::codex::{inside_root, patch_file_names};
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object,
};
use crate::port::offing_error::js_resolve;
use serde_json::{Map, Value};

fn edited_paths(tool_name: &str, input: &Map<String, Value>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for key in ["file_path", "path"] {
        if let Some(candidate) = input.get(key).and_then(Value::as_str)
            && !candidate.is_empty()
        {
            names.push(candidate.to_string());
        }
    }
    if tool_name == "apply_patch" {
        for key in ["command", "patch"] {
            if let Some(field) = input.get(key).and_then(Value::as_str)
                && !field.is_empty()
            {
                names.extend(patch_file_names(field));
            }
        }
    }
    names
}

/// Reads a Devin Local `PostToolUse` payload for `write`, `edit`, or `apply_patch`.
pub fn parse_devin_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    if let Some(event_name) = event.get("hook_event_name").and_then(Value::as_str)
        && event_name != "PostToolUse"
    {
        return None;
    }
    let tool_name = event.get("tool_name").and_then(Value::as_str)?;
    if !matches!(tool_name, "write" | "edit" | "apply_patch") {
        return None;
    }
    if let Some(response) = event.get("tool_response").and_then(object)
        && response.get("success") == Some(&Value::Bool(false))
    {
        return None;
    }
    let input = event.get("tool_input").and_then(object)?;
    let names = edited_paths(tool_name, input);
    if names.is_empty() {
        return None;
    }
    let reported_root = env_str(env, "DEVIN_PROJECT_DIR")?;
    if reported_root.is_empty() {
        return None;
    }
    let root = js_resolve(&[reported_root]);
    let files = inside_root(&root, &names);
    if files.is_empty() {
        return None;
    }
    Some(HookEdit { root, files })
}

pub fn devin_feedback_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, false)
}

/// Devin Local injects `hookSpecificOutput.additionalContext` for `PostToolUse`.
pub fn devin_response(findings: &[HookFinding]) -> HookResponse {
    let context = devin_feedback_text(findings);
    if context.is_empty() {
        return FAIL_OPEN;
    }
    let mut specific = Map::new();
    specific.insert("hookEventName".into(), Value::String("PostToolUse".into()));
    specific.insert("additionalContext".into(), Value::String(context));
    let mut document = Map::new();
    document.insert("hookSpecificOutput".into(), Value::Object(specific));
    HookResponse {
        stdout: format!(
            "{}\n",
            serde_json::to_string_pretty(&Value::Object(document)).unwrap_or_default()
        ),
        stderr: String::new(),
        exit_code: 0,
    }
}

pub fn adapter() -> HostAdapter {
    HostAdapter {
        id: "devin",
        parse: parse_devin_payload,
        respond: devin_response,
    }
}

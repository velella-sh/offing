//! Port of `src/agent-hooks/cursor.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object, path_in_root,
};
use crate::port::offing_error::js_resolve;
use serde_json::Value;

fn workspace_root(file_path: &str, roots: &[String], env: &Value) -> Option<String> {
    for root in roots {
        if root.is_empty() {
            continue;
        }
        let absolute = js_resolve(&[root]);
        if path_in_root(&absolute, file_path).is_some() {
            return Some(absolute);
        }
    }
    let fallback = env_str(env, "CURSOR_PROJECT_DIR")?;
    if fallback.is_empty() {
        return None;
    }
    Some(js_resolve(&[fallback]))
}

/// Reads a Cursor `afterFileEdit` payload.
pub fn parse_cursor_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    if let Some(event_name) = event.get("hook_event_name").and_then(Value::as_str)
        && event_name != "afterFileEdit"
    {
        return None;
    }
    let file_path = event
        .get("file_path")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())?;
    let roots: Vec<String> = event
        .get("workspace_roots")
        .and_then(Value::as_array)
        .map(|roots| {
            roots
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let root = workspace_root(file_path, &roots, env)?;
    let file = path_in_root(&root, file_path)?;
    Some(HookEdit {
        root,
        files: vec![file],
    })
}

pub fn cursor_audit_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, true)
}

/// Cursor's `afterFileEdit` cannot send text to the agent, so findings are an audit log on stderr.
pub fn cursor_response(findings: &[HookFinding]) -> HookResponse {
    let audit = cursor_audit_text(findings);
    if audit.is_empty() {
        return FAIL_OPEN;
    }
    HookResponse {
        stdout: String::new(),
        stderr: format!("{audit}\n"),
        exit_code: 0,
    }
}

pub fn adapter() -> HostAdapter {
    HostAdapter {
        id: "cursor",
        parse: parse_cursor_payload,
        respond: cursor_response,
    }
}

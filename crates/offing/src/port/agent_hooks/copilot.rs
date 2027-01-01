//! Port of `src/agent-hooks/copilot.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, object, path_in_root,
};
use crate::port::offing_error::{js_json_parse, js_resolve};
use serde_json::{Map, Value};

fn is_edit_tool(tool: &str) -> bool {
    matches!(
        tool,
        "create" | "edit" | "str_replace_editor" | "apply_patch" | "Write" | "Edit" | "MultiEdit"
    )
}

fn tool_arguments(value: Option<&Value>) -> Option<Map<String, Value>> {
    match value? {
        Value::String(text) => js_json_parse(text)
            .ok()
            .and_then(|value| value.as_object().cloned()),
        other => other.as_object().cloned(),
    }
}

fn edited_file_path(args: Option<&Map<String, Value>>) -> Option<&str> {
    let args = args?;
    for key in ["path", "file_path"] {
        if let Some(candidate) = args.get(key).and_then(Value::as_str)
            && !candidate.is_empty()
        {
            return Some(candidate);
        }
    }
    None
}

/// Reads a Copilot `postToolUse` payload for `create` or `edit`.
pub fn parse_copilot_payload(payload: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    if let Some(event_name) = event.get("hook_event_name").and_then(Value::as_str)
        && event_name != "PostToolUse"
    {
        return None;
    }
    let tool_name = match event.get("toolName") {
        Some(Value::String(tool)) => Some(tool.as_str()),
        _ => event.get("tool_name").and_then(Value::as_str),
    }?;
    if !is_edit_tool(tool_name) {
        return None;
    }
    let args_value = match event.get("toolArgs") {
        Some(Value::Null) | None => event.get("tool_input"),
        Some(value) => Some(value),
    };
    let args = tool_arguments(args_value);
    let file_path = edited_file_path(args.as_ref())?;
    let reported_root = event
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|cwd| !cwd.is_empty())?;
    let root = js_resolve(&[reported_root]);
    let file = path_in_root(&root, file_path)?;
    Some(HookEdit {
        root,
        files: vec![file],
    })
}

pub fn copilot_feedback_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, false)
}

/// Copilot appends `additionalContext` to the tool result; output is one compact JSON line.
pub fn copilot_response(findings: &[HookFinding]) -> HookResponse {
    let context = copilot_feedback_text(findings);
    if context.is_empty() {
        return FAIL_OPEN;
    }
    let mut document = Map::new();
    document.insert("additionalContext".into(), Value::String(context));
    HookResponse {
        stdout: format!(
            "{}\n",
            serde_json::to_string(&Value::Object(document)).unwrap_or_default()
        ),
        stderr: String::new(),
        exit_code: 0,
    }
}

fn parse_with_env(payload: &Value, _env: &Value) -> Option<HookEdit> {
    parse_copilot_payload(payload)
}

pub fn adapter() -> HostAdapter {
    HostAdapter {
        id: "copilot",
        parse: parse_with_env,
        respond: copilot_response,
    }
}

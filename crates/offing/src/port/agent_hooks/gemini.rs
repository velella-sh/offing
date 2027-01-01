//! Port of `src/agent-hooks/gemini.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object, path_in_root,
};
use crate::port::offing_error::js_resolve;
use serde_json::{Map, Value};

fn edited_file_path(event: &Map<String, Value>) -> Option<String> {
    let tool = event.get("tool_name").and_then(Value::as_str)?;
    if !matches!(tool, "write_file" | "replace") {
        return None;
    }
    let input = event.get("tool_input").and_then(object);
    let file_path = input
        .and_then(|input| input.get("file_path"))
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())?;
    Some(file_path.to_string())
}

fn project_root(event: &Map<String, Value>, env: &Value) -> Option<String> {
    let reported = event
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|cwd| !cwd.is_empty())
        .or_else(|| env_str(env, "GEMINI_PROJECT_DIR").filter(|root| !root.is_empty()))?;
    Some(js_resolve(&[reported]))
}

/// Reads a Gemini CLI `AfterTool` payload for `write_file` or `replace`.
pub fn parse_gemini_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    if let Some(event_name) = event.get("hook_event_name").and_then(Value::as_str)
        && event_name != "AfterTool"
    {
        return None;
    }
    let file_path = edited_file_path(event)?;
    let root = project_root(event, env)?;
    let file = path_in_root(&root, &file_path)?;
    Some(HookEdit {
        root,
        files: vec![file],
    })
}

pub fn gemini_feedback_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, false)
}

/// Gemini CLI parses stdout JSON: `hookSpecificOutput.additionalContext` and `systemMessage`.
pub fn gemini_response(findings: &[HookFinding]) -> HookResponse {
    let context = gemini_feedback_text(findings);
    if context.is_empty() {
        return FAIL_OPEN;
    }
    let noun = if findings.len() == 1 {
        "issue"
    } else {
        "issues"
    };
    let mut specific = Map::new();
    specific.insert("hookEventName".into(), Value::String("AfterTool".into()));
    specific.insert("additionalContext".into(), Value::String(context));
    let mut document = Map::new();
    document.insert(
        "systemMessage".into(),
        Value::String(format!(
            "Offing found {} lifecycle {noun} in the files just changed.",
            findings.len()
        )),
    );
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
        id: "gemini",
        parse: parse_gemini_payload,
        respond: gemini_response,
    }
}

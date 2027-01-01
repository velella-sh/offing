//! Port of `src/agent-hooks/codex.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object, relative_path,
};
use crate::port::offing_error::{js_resolve, js_trim};
use serde_json::{Map, Value};

const PATCH_ADD_HEADER: &str = "*** Add File: ";
const PATCH_UPDATE_HEADER: &str = "*** Update File: ";

/// The repository-relative paths a Codex patch adds or updates, in document order, without duplicates.
pub fn patch_file_names(command: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for line in command.split('\n') {
        let rest = line
            .strip_prefix(PATCH_ADD_HEADER)
            .or_else(|| line.strip_prefix(PATCH_UPDATE_HEADER))
            .unwrap_or_default();
        let name = js_trim(rest);
        if name.is_empty() || files.iter().any(|existing| existing == name) {
            continue;
        }
        files.push(name.to_string());
    }
    files
}

/// Keeps the paths that stay inside the repository root, forward-slashed, in a stable order.
pub fn inside_root(root: &str, names: &[String]) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for name in names {
        let target = js_resolve(&[root, name]);
        let file = relative_path(root, &target);
        if file.is_empty() || file == ".." || file.starts_with("../") {
            continue;
        }
        if !files.iter().any(|existing| existing == &file) {
            files.push(file);
        }
    }
    files
}

/// Reads a Codex `PostToolUse` payload for a patch.
pub fn parse_codex_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    let tool = event.get("tool_name").and_then(Value::as_str)?;
    if !matches!(tool, "apply_patch" | "Edit" | "Write") {
        return None;
    }
    let input = event.get("tool_input").and_then(object);
    let mut names: Vec<String> = Vec::new();
    if let Some(command) = input
        .and_then(|input| input.get("command"))
        .and_then(Value::as_str)
        && !command.is_empty()
    {
        names.extend(patch_file_names(command));
    }
    if let Some(file_path) = input
        .and_then(|input| input.get("file_path"))
        .and_then(Value::as_str)
        && !file_path.is_empty()
    {
        names.push(file_path.to_string());
    }
    if names.is_empty() {
        return None;
    }
    let reported_root = event
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|cwd| !cwd.is_empty())
        .or_else(|| env_str(env, "CODEX_PROJECT_DIR").filter(|root| !root.is_empty()))?;
    let root = js_resolve(&[reported_root]);
    let files = inside_root(&root, &names);
    if files.is_empty() {
        return None;
    }
    Some(HookEdit { root, files })
}

pub fn codex_feedback_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, true)
}

/// Codex reads stdout JSON: `hookSpecificOutput.additionalContext` and `systemMessage`.
pub fn codex_response(findings: &[HookFinding]) -> HookResponse {
    let context = codex_feedback_text(findings);
    if context.is_empty() {
        return FAIL_OPEN;
    }
    let noun = if findings.len() == 1 {
        "issue"
    } else {
        "issues"
    };
    let mut output = Map::new();
    output.insert("hookEventName".into(), Value::String("PostToolUse".into()));
    output.insert("additionalContext".into(), Value::String(context));
    let mut document = Map::new();
    document.insert(
        "systemMessage".into(),
        Value::String(format!(
            "Offing found {} lifecycle {noun} in the files just changed.",
            findings.len()
        )),
    );
    document.insert("hookSpecificOutput".into(), Value::Object(output));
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
        id: "codex",
        parse: parse_codex_payload,
        respond: codex_response,
    }
}

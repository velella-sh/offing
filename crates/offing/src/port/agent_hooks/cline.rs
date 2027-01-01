//! Port of `src/agent-hooks/cline.ts`.

use crate::port::agent_hooks::claude_code::feedback_text;
use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object, path_in_root,
};
use crate::port::offing_error::js_resolve;
use serde_json::{Map, Value};

fn is_edit_tool(tool: &str) -> bool {
    matches!(
        tool,
        "write_to_file"
            | "replace_in_file"
            | "insert_content"
            | "write_file"
            | "edit_file"
            | "editor"
    )
}

fn edit_call(event: &Map<String, Value>) -> Option<Map<String, Value>> {
    if let Some(extension) = event.get("postToolUse").and_then(object) {
        let tool = extension.get("toolName").and_then(Value::as_str);
        if !tool.is_some_and(is_edit_tool) {
            return None;
        }
        if extension.get("success") == Some(&Value::Bool(false)) {
            return None;
        }
        return Some(
            extension
                .get("parameters")
                .and_then(object)
                .cloned()
                .unwrap_or_default(),
        );
    }
    let cli = event.get("tool_result").and_then(object)?;
    let name = cli.get("name").and_then(Value::as_str);
    if !name.is_some_and(is_edit_tool) {
        return None;
    }
    if let Some(error) = cli.get("error")
        && !error.is_null()
    {
        return None;
    }
    Some(
        cli.get("input")
            .and_then(object)
            .cloned()
            .unwrap_or_default(),
    )
}

fn edited_file_path(parameters: &Map<String, Value>) -> Option<&str> {
    for key in ["path", "filePath", "file_path"] {
        if let Some(candidate) = parameters.get(key).and_then(Value::as_str)
            && !candidate.is_empty()
        {
            return Some(candidate);
        }
    }
    None
}

fn root_contains(root: &str, file_path: &str) -> bool {
    let absolute = js_resolve(&[root]);
    path_in_root(&absolute, file_path).is_some()
}

fn workspace_root(file_path: &str, roots: &[String], env: &Value) -> Option<String> {
    let mut candidates: Vec<&str> = roots.iter().map(String::as_str).collect();
    if let Some(pwd) = env_str(env, "PWD").filter(|pwd| !pwd.is_empty()) {
        candidates.push(pwd);
    }
    for candidate in candidates {
        let absolute = js_resolve(&[candidate]);
        if root_contains(&absolute, file_path) {
            return Some(absolute);
        }
    }
    None
}

/// Reads a Cline `PostToolUse` payload (VS Code extension or CLI/SDK `tool_result`).
pub fn parse_cline_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    if let Some(hook_name) = event.get("hookName").and_then(Value::as_str)
        && !matches!(hook_name, "PostToolUse" | "tool_result")
    {
        return None;
    }
    let parameters = edit_call(event)?;
    let file_path = edited_file_path(&parameters)?;
    let roots: Vec<String> = event
        .get("workspaceRoots")
        .and_then(Value::as_array)
        .map(|roots| {
            roots
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let cwd = event
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|cwd| !cwd.is_empty())
        .or_else(|| env_str(env, "PWD"));
    let root = workspace_root(
        file_path,
        &roots,
        &serde_json::json!({ "PWD": cwd.map(Value::from).unwrap_or(Value::Null) }),
    )?;
    let file = path_in_root(&root, file_path)?;
    Some(HookEdit {
        root,
        files: vec![file],
    })
}

pub fn cline_feedback_text(findings: &[HookFinding]) -> String {
    feedback_text(findings, false)
}

/// Cline reads the hook's stdout as JSON; the hook exits `0`.
pub fn cline_response(findings: &[HookFinding]) -> HookResponse {
    let context = cline_feedback_text(findings);
    if context.is_empty() {
        return FAIL_OPEN;
    }
    let mut map = Map::new();
    map.insert("cancel".into(), Value::Bool(false));
    map.insert("contextModification".into(), Value::String(context.clone()));
    map.insert("context".into(), Value::String(context));
    HookResponse {
        stdout: format!(
            "{}\n",
            serde_json::to_string(&Value::Object(map)).unwrap_or_default()
        ),
        stderr: String::new(),
        exit_code: 0,
    }
}

pub fn adapter() -> HostAdapter {
    HostAdapter {
        id: "cline",
        parse: parse_cline_payload,
        respond: cline_response,
    }
}

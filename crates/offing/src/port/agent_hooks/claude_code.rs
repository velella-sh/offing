//! Port of `src/agent-hooks/claude-code.ts`.

use crate::port::agent_hooks::index::FAIL_OPEN;
use crate::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, env_str, object, path_in_root,
};
use crate::port::offing_error::{js_number_to_string, js_resolve};
use serde_json::Value;

/// The most lines `respond` prints: enough for a handful of findings, short enough for a model to read in one turn.
pub const MAX_FEEDBACK_LINES: usize = 20;

fn is_edit_tool(tool: &str) -> bool {
    matches!(tool, "Write" | "Edit" | "MultiEdit")
}

/// Reads a Claude Code `PostToolUse` payload for `Write`, `Edit`, or `MultiEdit`.
pub fn parse_claude_code_payload(payload: &Value, env: &Value) -> Option<HookEdit> {
    let event = object(payload)?;
    let tool = event.get("tool_name").and_then(Value::as_str)?;
    if !is_edit_tool(tool) {
        return None;
    }
    let input = event.get("tool_input").and_then(object);
    let file_path = input
        .and_then(|input| input.get("file_path"))
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())?;
    let reported_root = event
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|cwd| !cwd.is_empty())
        .or_else(|| env_str(env, "CLAUDE_PROJECT_DIR").filter(|root| !root.is_empty()))?;
    let root = js_resolve(&[reported_root]);
    let file = path_in_root(&root, file_path)?;
    Some(HookEdit {
        root,
        files: vec![file],
    })
}

pub(crate) fn finding_lines(finding: &HookFinding, index: usize, fix_hints: bool) -> Vec<String> {
    let line = finding
        .finding
        .location
        .line
        .map(|line| format!(":{}", js_number_to_string(line)))
        .unwrap_or_default();
    let mut lines = vec![format!(
        "{index}) [{}] {} — {}{}",
        crate::port::offing_error::severity_text(&finding.finding.severity),
        finding.finding.title,
        finding.finding.location.path,
        line
    )];
    if let Some(replacement) = &finding.finding.replacement {
        lines.push(format!("   Replacement: {replacement}"));
    }
    if fix_hints {
        if let Some(version) = &finding.suggested_version {
            lines.push(format!("   Suggested version: {version}"));
        }
        if let Some(command) = &finding.fix_command {
            lines.push(format!("   Run: {command}"));
        }
    }
    if let Some(evidence) = finding.finding.sources.first() {
        lines.push(format!("   Evidence: {}", evidence.url));
    }
    lines
}

pub(crate) fn feedback_text(findings: &[HookFinding], fix_hints: bool) -> String {
    let Some(first) = findings.first() else {
        return String::new();
    };
    let file = &first.finding.location.path;
    let noun = if findings.len() == 1 {
        "issue"
    } else {
        "issues"
    };
    let footer = [
        "",
        "Fix this before continuing; nothing was changed automatically.",
    ];
    let budget = MAX_FEEDBACK_LINES - footer.len();
    let mut lines = vec![format!(
        "Offing found {} lifecycle {noun} in {file}:",
        findings.len()
    )];
    let mut shown = 0usize;
    for (index, finding) in findings.iter().enumerate() {
        let block = finding_lines(finding, index + 1, fix_hints);
        let reserve = usize::from(index + 1 < findings.len());
        if lines.len() + block.len() > budget - reserve {
            break;
        }
        lines.extend(block);
        shown += 1;
    }
    if shown < findings.len() {
        let rest = findings.len() - shown;
        let rest_noun = if rest == 1 { "finding" } else { "findings" };
        lines.push(format!(
            "… and {rest} more {rest_noun}; run `offing scan .` to see them all."
        ));
    }
    lines.extend(footer.iter().map(|line| line.to_string()));
    lines.join("\n")
}

/// Claude Code shows a `PostToolUse` hook's stderr to the model when the hook exits `2`.
pub fn claude_code_feedback(findings: &[HookFinding]) -> HookResponse {
    let text = feedback_text(findings, true);
    if text.is_empty() {
        return FAIL_OPEN;
    }
    HookResponse {
        stdout: String::new(),
        stderr: format!("{text}\n"),
        exit_code: 2,
    }
}

pub fn adapter() -> HostAdapter {
    HostAdapter {
        id: "claude-code",
        parse: parse_claude_code_payload,
        respond: claude_code_feedback,
    }
}

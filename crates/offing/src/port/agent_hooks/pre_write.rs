//! Port of `src/agent-hooks/pre-write.ts`.
//!
//! Deferred seams: `agent-guard.ts` (owner: servers, wave 4) and `check-snippet.ts` (owner: artifacts,
//! wave 3). The pure path/preview logic lives here, and the guard boundary is an injected
//! [`SnippetEvaluator`]. Production wiring joins those owners after their gates pass; the local severity
//! and input-validation helpers mirror the baseline until then.

use crate::port::agent_hooks::codex::codex_feedback_text;
use crate::port::agent_hooks::index::fail_open;
use crate::port::agent_hooks::pending_patch::{pending_patches, preview_patch};
use crate::port::agent_hooks::types::{HookFinding, HookResponse};
use crate::port::offing_error::{PortError, PortResult, js_resolve};
use crate::port::paths::relative_posix;
use crate::types::Severity;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::io::Read;
use std::path::Path;

/// The largest snippet content, in bytes, that a single check accepts.
pub const MAX_SNIPPET_CONTENT_BYTES: usize = 1_000_000;
pub const MAX_SNIPPET_PATH_LENGTH: usize = 256;

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

pub fn record(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

fn is_absolute_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || path.starts_with('\\')
        || (bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'/' || bytes[2] == b'\\'))
}

fn dirname(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        Some(_) => ".".to_string(),
        None => {
            if path == "/" {
                "/".to_string()
            } else {
                ".".to_string()
            }
        }
    }
}

fn relative_path(root: &str, target: &str) -> String {
    relative_posix(root, target).unwrap_or_default()
}

pub fn inside(root: &str, target: &str) -> bool {
    let path = relative_path(root, target);
    !path.is_empty() && path != ".." && !path.starts_with("../") && !is_absolute_path(&path)
}

/// Validate the target and each existing ancestor before reading a pending edit's original.
pub fn target_path(root: &str, file: &Value) -> PortResult<Option<String>> {
    let Some(file) = file.as_str().filter(|file| !file.is_empty()) else {
        return Ok(None);
    };
    let target = js_resolve(&[root, file]);
    if !inside(root, &target) {
        return Ok(None);
    }
    let mut candidate = target.clone();
    while candidate != root {
        let info = match std::fs::symlink_metadata(&candidate) {
            Ok(info) => Some(info),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(PortError::plain(format!("{error}: {candidate}")));
            }
        };
        if info.is_some() {
            let actual = std::fs::canonicalize(&candidate)
                .map_err(|error| PortError::plain(format!("{error}: {candidate}")))?
                .to_string_lossy()
                .into_owned();
            let actual_root = std::fs::canonicalize(root)
                .map_err(|error| PortError::plain(format!("{error}: {root}")))?
                .to_string_lossy()
                .into_owned();
            if actual != actual_root && !inside(&actual_root, &actual) {
                return Ok(None);
            }
            break;
        }
        let parent = dirname(&candidate);
        if parent == candidate {
            break;
        }
        candidate = parent;
    }
    Ok(Some(target))
}

/// Reads a regular file up to the snippet limit, refusing anything larger or unreadable as a whole file.
pub fn original_content(path: &str) -> PortResult<Option<String>> {
    let metadata =
        std::fs::metadata(path).map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    if !metadata.file_type().is_file() || metadata.len() > MAX_SNIPPET_CONTENT_BYTES as u64 {
        return Ok(None);
    }
    let file =
        std::fs::File::open(path).map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    let info = file
        .metadata()
        .map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    if !info.file_type().is_file() || info.len() > MAX_SNIPPET_CONTENT_BYTES as u64 {
        return Ok(None);
    }
    let size = info.len();
    let mut buffer = Vec::with_capacity(size as usize + 1);
    file.take(size + 1)
        .read_to_end(&mut buffer)
        .map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    if buffer.len() as u64 != size {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&buffer).into_owned()))
}

fn encode_utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn decode_utf16(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn find_units(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if from > haystack.len() {
        return None;
    }
    if needle.is_empty() {
        return Some(from);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    (from..=haystack.len() - needle.len())
        .find(|index| &haystack[*index..*index + needle.len()] == needle)
}

fn replace_all_units(content: &[u16], old: &[u16], replacement: &[u16]) -> Vec<u16> {
    let mut output = Vec::with_capacity(content.len());
    let mut cursor = 0usize;
    while let Some(position) = find_units(content, old, cursor) {
        output.extend_from_slice(&content[cursor..position]);
        output.extend_from_slice(replacement);
        cursor = position + old.len();
    }
    output.extend_from_slice(&content[cursor..]);
    output
}

pub fn replace_all_within_limit(
    text: &str,
    old: &str,
    replacement: &str,
    first: usize,
) -> Option<String> {
    let content = encode_utf16(text);
    let old_units = encode_utf16(old);
    let replacement_units = encode_utf16(replacement);
    if old_units.is_empty() {
        return Some(text.to_string());
    }
    let mut size = content.len() as i64;
    let mut at = find_units(&content, &old_units, first);
    while let Some(position) = at {
        size += replacement_units.len() as i64 - old_units.len() as i64;
        if size > MAX_SNIPPET_CONTENT_BYTES as i64 {
            return None;
        }
        at = find_units(&content, &old_units, position + old_units.len());
    }
    Some(decode_utf16(&replace_all_units(
        &content,
        &old_units,
        &replacement_units,
    )))
}

pub fn preview_edit(original: &str, input: &Value) -> Option<String> {
    let input = input.as_object()?;
    let mut content = encode_utf16(original);
    let edits: Vec<Option<&Map<String, Value>>> = match input.get("edits") {
        Some(Value::Array(items)) => items.iter().map(Value::as_object).collect(),
        _ => vec![Some(input)],
    };
    for edit in edits {
        let change = edit?;
        let old = change
            .get("old_string")
            .and_then(Value::as_str)
            .filter(|old| !old.is_empty())?;
        let replacement = change.get("new_string").and_then(Value::as_str)?;
        let old_units = encode_utf16(old);
        let at = find_units(&content, &old_units, 0)?;
        let replacement_units = encode_utf16(replacement);
        if change.get("replace_all") == Some(&Value::Bool(true)) {
            let mut size = content.len() as i64;
            let mut scan = Some(at);
            while let Some(position) = scan {
                size += replacement_units.len() as i64 - old_units.len() as i64;
                if size > MAX_SNIPPET_CONTENT_BYTES as i64 {
                    return None;
                }
                scan = find_units(&content, &old_units, position + old_units.len());
            }
            content = replace_all_units(&content, &old_units, &replacement_units);
        } else {
            let mut next =
                Vec::with_capacity(content.len() - old_units.len() + replacement_units.len());
            next.extend_from_slice(&content[..at]);
            next.extend_from_slice(&replacement_units);
            next.extend_from_slice(&content[at + old_units.len()..]);
            content = next;
        }
        if decode_utf16(&content).len() > MAX_SNIPPET_CONTENT_BYTES {
            return None;
        }
    }
    Some(decode_utf16(&content))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingFile {
    pub path: String,
    pub content: String,
}

pub fn patch_files(root: &str, command: &str) -> PortResult<Vec<PendingFile>> {
    let mut files = Vec::new();
    for patch in pending_patches(command) {
        let target = target_path(root, &Value::String(patch.path.clone()))?;
        let destination = match patch.move_to.as_deref().filter(|to| !to.is_empty()) {
            Some(move_to) => target_path(root, &Value::String(move_to.to_string()))?,
            None => target.clone(),
        };
        let (Some(target), Some(destination)) = (target, destination) else {
            continue;
        };
        let original = if patch.add {
            Some(String::new())
        } else {
            original_content(&target).ok().flatten()
        };
        let Some(original) = original else {
            continue;
        };
        let Some(content) = preview_patch(&patch, &original) else {
            continue;
        };
        files.push(PendingFile {
            path: relative_path(root, &destination),
            content,
        });
    }
    Ok(files)
}

pub fn pending_files(
    root: &str,
    host: &str,
    tool: &Value,
    input: &Map<String, Value>,
) -> PortResult<Vec<PendingFile>> {
    if host == "codex"
        && tool.as_str() == Some("apply_patch")
        && let Some(command) = input.get("command").and_then(Value::as_str)
    {
        return patch_files(root, command);
    }
    let Some(tool_name) = tool.as_str() else {
        return Ok(Vec::new());
    };
    if !matches!(tool_name, "Write" | "Edit" | "MultiEdit" | "StrReplace") {
        return Ok(Vec::new());
    }
    let file_value = input.get("file_path").unwrap_or(&Value::Null);
    let Some(target) = target_path(root, file_value)? else {
        return Ok(Vec::new());
    };
    let path = relative_path(root, &target);
    if let Some(content) = input.get("content").and_then(Value::as_str) {
        return Ok(vec![PendingFile {
            path,
            content: content.to_string(),
        }]);
    }
    let Some(original) = original_content(&target)? else {
        return Ok(Vec::new());
    };
    let Some(content) = preview_edit(&original, &Value::Object(input.clone())) else {
        return Ok(Vec::new());
    };
    Ok(vec![PendingFile { path, content }])
}

fn severity_rank(severity: &Severity) -> i32 {
    match severity {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

/// Package-local copy of `agent-guard.meetsGuardThreshold`; replace with that module once ported.
pub fn meets_guard_threshold(severity: Option<&Severity>, gate: &str) -> bool {
    let Some(severity) = severity else {
        return false;
    };
    if gate == "none" {
        return false;
    }
    let rank = severity_rank(severity);
    let gate_rank = match gate {
        "info" => 0,
        "low" => 1,
        "medium" => 2,
        "high" => 3,
        "critical" => 4,
        _ => -1,
    };
    rank >= gate_rank
}

/// Package-local copy of the pure `check-snippet.snippetInputProblem` validation until that module is ported.
pub fn snippet_input_problem(path: &str, content: &str) -> Option<String> {
    if path.is_empty() {
        return Some("path must be a non-empty repository-relative path.".to_string());
    }
    let bytes = path.as_bytes();
    if path.starts_with('/')
        || path.starts_with('\\')
        || (bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'/' || bytes[2] == b'\\'))
    {
        return Some(format!(
            "path must be relative to the repository root, not absolute: {path}"
        ));
    }
    if path.split(['\\', '/']).any(|segment| segment == "..") {
        return Some(format!("path must stay inside the repository: {path}"));
    }
    if path.encode_utf16().count() > MAX_SNIPPET_PATH_LENGTH {
        return Some(format!(
            "path is longer than {MAX_SNIPPET_PATH_LENGTH} characters."
        ));
    }
    if content.len() > MAX_SNIPPET_CONTENT_BYTES {
        return Some(format!(
            "content is larger than {MAX_SNIPPET_CONTENT_BYTES} bytes."
        ));
    }
    None
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnippetAssessment {
    pub decision: String,
    pub findings: Vec<HookFinding>,
}

/// Injected guard boundary for pre-write checks.
pub trait SnippetEvaluator {
    fn input_problem(&self, path: &str, content: &str) -> Option<String>;
    fn assess(&self, path: &str, content: &str, gate: &str) -> PortResult<SnippetAssessment>;
}

fn pending_cwd<'a>(
    host: &str,
    event: Option<&'a Map<String, Value>>,
    env: &'a Value,
) -> Option<&'a str> {
    let workspace_roots = event
        .and_then(|event| event.get("workspace_roots"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let fallback = match host {
        "cursor" => env.get("CURSOR_PROJECT_DIR"),
        "codex" => env.get("CODEX_PROJECT_DIR"),
        _ => env.get("CLAUDE_PROJECT_DIR"),
    };
    let nullish = |value: Option<&'a Value>| value.filter(|value| !value.is_null());
    let cwd = nullish(event.and_then(|event| event.get("cwd")))
        .or_else(|| nullish(workspace_roots.first()))
        .or_else(|| nullish(fallback))?;
    cwd.as_str().filter(|cwd| is_absolute_path(cwd))
}

pub type ObserveFn<'a> = &'a mut dyn FnMut(&str, &[HookFinding]);

pub fn proposed_findings(
    host: &str,
    payload: &Value,
    env: &Value,
    gate: &str,
    observe: Option<ObserveFn<'_>>,
    evaluator: &dyn SnippetEvaluator,
) -> PortResult<Vec<HookFinding>> {
    let event = record(payload);
    let input = event
        .and_then(|event| event.get("tool_input"))
        .and_then(record);
    let Some(input) = input else {
        return Ok(Vec::new());
    };
    let Some(cwd) = pending_cwd(host, event, env) else {
        return Ok(Vec::new());
    };
    let root = js_resolve(&[cwd]);
    let tool = event
        .and_then(|event| event.get("tool_name"))
        .unwrap_or(&Value::Null);
    let mut findings = Vec::new();
    for pending in pending_files(&root, host, tool, input)? {
        if evaluator
            .input_problem(&pending.path, &pending.content)
            .is_some()
        {
            continue;
        }
        let assessment = evaluator.assess(&pending.path, &pending.content, gate)?;
        if assessment.decision != "block" {
            continue;
        }
        for finding in assessment.findings {
            if meets_guard_threshold(Some(&finding.finding.severity), gate) {
                findings.push(finding);
            }
        }
    }
    if let Some(callback) = observe {
        callback(&root, &findings);
    }
    Ok(findings)
}

/// The pre-write response with injected snippet validation and assessment.
pub fn pre_write_response_with(
    host: &str,
    payload: &Value,
    env: &Value,
    gate: &str,
    observe: Option<ObserveFn<'_>>,
    evaluator: &dyn SnippetEvaluator,
) -> PortResult<HookResponse> {
    let findings = proposed_findings(host, payload, env, gate, observe, evaluator)?;
    if findings.is_empty() {
        return Ok(fail_open());
    }
    let reason = codex_feedback_text(&findings);
    if host == "cursor" {
        let mut document = Map::new();
        document.insert("permission".into(), Value::String("deny".into()));
        document.insert("agent_message".into(), Value::String(reason));
        let stdout = serde_json::to_string(&Value::Object(document)).unwrap_or_default();
        return Ok(HookResponse {
            stdout: format!("{stdout}\n"),
            stderr: String::new(),
            exit_code: 0,
        });
    }
    Ok(HookResponse {
        stdout: String::new(),
        stderr: format!("{reason}\n"),
        exit_code: 2,
    })
}

/// The un-injected entry point defers to the seam instead of faking a clean result.
pub fn pre_write_response(
    _host: &str,
    _payload: &Value,
    _env: &Value,
    _gate: &str,
    _observe: Option<ObserveFn<'_>>,
) -> PortResult<HookResponse> {
    Err(PortError::plain(
        "pre-write checking requires an injected snippet evaluator until agent-guard and check-snippet are ported",
    ))
}

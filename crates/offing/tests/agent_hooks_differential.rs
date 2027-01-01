use offing::differential::{Outcome, replay};
use offing::port::agent_hooks::claude_code::{claude_code_feedback, parse_claude_code_payload};
use offing::port::agent_hooks::cline::{cline_response, parse_cline_payload};
use offing::port::agent_hooks::codex::{codex_response, parse_codex_payload, patch_file_names};
use offing::port::agent_hooks::copilot::{copilot_response, parse_copilot_payload};
use offing::port::agent_hooks::cursor::{cursor_response, parse_cursor_payload};
use offing::port::agent_hooks::devin::{devin_response, parse_devin_payload};
use offing::port::agent_hooks::gemini::{gemini_response, parse_gemini_payload};
use offing::port::agent_hooks::index::findings_for_edit;
use offing::port::agent_hooks::json_edit::{HookJson, insert_hook, remove_hook};
use offing::port::agent_hooks::pending_patch::{FilePatch, pending_patches, preview_patch};
use offing::port::agent_hooks::pre_write::{
    SnippetAssessment, SnippetEvaluator, pre_write_response_with, snippet_input_problem,
};
use offing::port::agent_hooks::registry::built_in_host_hooks;
use offing::port::agent_hooks::session_start::run_session_start_with;
use offing::port::agent_hooks::setup_report::hooks_file_report;
use offing::port::agent_hooks::types::{HookEdit, HookFinding, HookResponse};
use offing::port::init_agents::{
    self, InitClaudeHooksResult, with_claude_code_post_tool_use, with_codex_post_tool_use,
    with_copilot_post_tool_use, with_cursor_after_file_edit, with_devin_post_tool_use,
    with_gemini_after_tool,
};
use offing::port::offing_error::{PortError, PortResult};
use serde::Serialize;
use serde_json::{Map, Number, Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "offing-{prefix}-{}-{nanos}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn replace_root(value: Value, root: &str) -> Value {
    match value {
        Value::String(text) => Value::String(text.replace("$ROOT", root)),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| replace_root(item, root))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, replace_root(item, root)))
                .collect(),
        ),
        other => other,
    }
}

fn write_files(root: &Path, files: Option<&Value>) -> Result<(), String> {
    let Some(Value::Object(files)) = files else {
        return Ok(());
    };
    for (name, content) in files {
        let content = content
            .as_str()
            .ok_or_else(|| format!("fixture file {name} must be a string"))?;
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("mkdir {}: {error}", parent.display()))?;
        }
        fs::write(&path, content).map_err(|error| format!("write {}: {error}", path.display()))?;
    }
    Ok(())
}

struct RecordedAssessment {
    path: String,
    content: String,
    findings: Vec<HookFinding>,
}

struct RecordedEvaluator {
    entries: Vec<RecordedAssessment>,
}

impl SnippetEvaluator for RecordedEvaluator {
    fn input_problem(&self, path: &str, content: &str) -> Option<String> {
        snippet_input_problem(path, content)
    }

    fn assess(&self, path: &str, content: &str, _gate: &str) -> PortResult<SnippetAssessment> {
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.path == path && entry.content == content)
            .ok_or_else(|| PortError::plain(format!("missing recorded assessment for {path}")))?;
        Ok(SnippetAssessment {
            decision: if entry.findings.is_empty() {
                "allow".to_owned()
            } else {
                "block".to_owned()
            },
            findings: entry.findings.clone(),
        })
    }
}

fn recorded_evaluator(input: &Value) -> Result<RecordedEvaluator, String> {
    let mut entries = Vec::new();
    if let Some(items) = input.get("assessments").and_then(Value::as_array) {
        for item in items {
            let path = item
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "assessment path must be a string".to_owned())?;
            let content = item
                .get("content")
                .and_then(Value::as_str)
                .ok_or_else(|| "assessment content must be a string".to_owned())?;
            let findings = item
                .get("findings")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|finding| {
                    serde_json::from_value(finding)
                        .map_err(|error| format!("invalid assessment finding: {error}"))
                })
                .collect::<Result<Vec<HookFinding>, String>>()?;
            entries.push(RecordedAssessment {
                path: path.to_owned(),
                content: content.to_owned(),
                findings,
            });
        }
    }
    Ok(RecordedEvaluator { entries })
}

fn prewrite_outcome(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("prewrite");
    write_files(temp.path(), input.get("files"))?;
    let root = temp.path().to_string_lossy().into_owned();
    let payload = replace_root(input.get("payload").cloned().unwrap_or(Value::Null), &root);
    let env = replace_root(
        input.get("env").cloned().unwrap_or_else(|| json!({})),
        &root,
    );
    let evaluator = recorded_evaluator(input)?;
    let host = input.get("host").and_then(Value::as_str).unwrap_or("");
    let gate = input
        .get("gate")
        .and_then(Value::as_str)
        .unwrap_or("medium");
    result_outcome(pre_write_response_with(
        host, &payload, &env, gate, None, &evaluator,
    ))
}

const HOOKS: &str = include_str!("../../../rust/module-cases/agent-hooks.json");

fn normal_number(number: Number) -> Value {
    if number.is_f64()
        && let Some(value) = number.as_f64()
        && value.is_finite()
        && value.fract() == 0.0
        && value.abs() <= 9_007_199_254_740_991.0
    {
        return if value < 0.0 {
            Value::from(value as i64)
        } else {
            Value::from(value as u64)
        };
    }
    Value::Number(number)
}

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => normal_number(number),
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn option_outcome<T: Serialize>(value: Option<T>) -> Result<Outcome, String> {
    match value {
        Some(value) => value_outcome(value),
        None => Ok(Outcome::Undefined),
    }
}

fn result_outcome<T: Serialize>(result: PortResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => Ok(error_outcome(error)),
    }
}

fn error_outcome(error: PortError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn hook_findings(value: Option<&Value>) -> Result<Vec<HookFinding>, String> {
    let items = value.and_then(Value::as_array).cloned().unwrap_or_default();
    HookFinding::from_values(&items).ok_or_else(|| "invalid hook finding fixture".to_owned())
}

fn normalize_recorded_path(path: &str) -> String {
    let slash = path.replace('\\', "/");
    let bytes = slash.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        slash[2..].to_owned()
    } else {
        slash
    }
}

fn host_parse(host: &str, payload: &Value, env: &Value) -> Option<HookEdit> {
    let edit = match host {
        "claude-code" => parse_claude_code_payload(payload, env),
        "cline" => parse_cline_payload(payload, env),
        "codex" => parse_codex_payload(payload, env),
        "copilot" => parse_copilot_payload(payload),
        "cursor" => parse_cursor_payload(payload, env),
        "devin" => parse_devin_payload(payload, env),
        "gemini" => parse_gemini_payload(payload, env),
        _ => None,
    }?;
    Some(HookEdit {
        root: normalize_recorded_path(&edit.root),
        files: edit.files,
    })
}

fn host_respond(host: &str, findings: &[HookFinding]) -> Option<HookResponse> {
    Some(match host {
        "claude-code" => claude_code_feedback(findings),
        "cline" => cline_response(findings),
        "codex" => codex_response(findings),
        "copilot" => copilot_response(findings),
        "cursor" => cursor_response(findings),
        "devin" => devin_response(findings),
        "gemini" => gemini_response(findings),
        _ => return None,
    })
}

fn constant(key: &str) -> Option<Value> {
    Some(match key {
        "CLAUDE_CODE_HOOK_COMMAND" => json!(init_agents::CLAUDE_CODE_HOOK_COMMAND),
        "CODEX_HOOKS_FILE" => json!(init_agents::CODEX_HOOKS_FILE),
        "CURSOR_RULES_FILE" => json!(init_agents::CURSOR_RULES_FILE),
        "CURSOR_RULE_PREFIX" => json!(init_agents::CURSOR_RULE_PREFIX),
        "GEMINI_HOOK_TIMEOUT_MS" => json!(init_agents::GEMINI_HOOK_TIMEOUT_MS),
        "COPILOT_HOOK_TIMEOUT_SEC" => json!(init_agents::COPILOT_HOOK_TIMEOUT_SEC),
        "DEVIN_HOOK_MATCHER" => json!(init_agents::DEVIN_HOOK_MATCHER),
        "CLINE_HOOK_SCRIPT" => json!(init_agents::CLINE_HOOK_SCRIPT),
        _ => return None,
    })
}

fn hooks_adapter(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input `op` must be a string".to_owned())?;
    match op {
        "findingsForEdit" => {
            let findings: Vec<offing::types::Finding> = serde_json::from_value(
                input
                    .get("findings")
                    .cloned()
                    .unwrap_or(Value::Array(Vec::new())),
            )
            .map_err(|error| format!("invalid findings fixture: {error}"))?;
            let edit: HookEdit =
                serde_json::from_value(input.get("edit").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid hook edit fixture: {error}"))?;
            value_outcome(findings_for_edit(&findings, &edit))
        }
        "host.parse" => {
            let host = input.get("host").and_then(Value::as_str).unwrap_or("");
            let payload = input.get("payload").unwrap_or(&Value::Null);
            let env = input.get("env").cloned().unwrap_or_else(|| json!({}));
            option_outcome(host_parse(host, payload, &env))
        }
        "host.respond" => {
            let host = input.get("host").and_then(Value::as_str).unwrap_or("");
            let findings = hook_findings(input.get("findings"))?;
            let response = host_respond(host, &findings)
                .ok_or_else(|| format!("unknown host fixture {host}"))?;
            value_outcome(response)
        }
        "codex.patchFileNames" => value_outcome(patch_file_names(
            input.get("command").and_then(Value::as_str).unwrap_or(""),
        )),
        "json.insert" => {
            let spec: HookJson =
                serde_json::from_value(input.get("spec").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid hook spec: {error}"))?;
            result_outcome(insert_hook(
                input.get("text").and_then(Value::as_str).unwrap_or(""),
                &spec,
            ))
        }
        "json.remove" => {
            let spec: HookJson =
                serde_json::from_value(input.get("spec").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid hook spec: {error}"))?;
            result_outcome(remove_hook(
                input.get("text").and_then(Value::as_str).unwrap_or(""),
                &spec,
            ))
        }
        "pending.patches" => value_outcome(pending_patches(
            input.get("command").and_then(Value::as_str).unwrap_or(""),
        )),
        "pending.preview" => {
            let patch: FilePatch =
                serde_json::from_value(input.get("patch").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid patch fixture: {error}"))?;
            option_outcome(preview_patch(
                &patch,
                input.get("original").and_then(Value::as_str).unwrap_or(""),
            ))
        }
        "setup.report" => {
            let result: InitClaudeHooksResult =
                serde_json::from_value(input.get("result").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid init result fixture: {error}"))?;
            let dry_run = input
                .get("dryRun")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let remove = input
                .get("remove")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let done = input.get("done").and_then(Value::as_str).unwrap_or("");
            value_outcome(hooks_file_report(&result, dry_run, remove, done))
        }
        "registry.builtIn" => {
            let hooks: Vec<Value> = built_in_host_hooks()
                .into_iter()
                .map(|hook| {
                    json!({
                        "id": hook.adapter.id,
                        "stability": hook.stability,
                        "markers": hook.markers,
                        "binaries": hook.binaries,
                    })
                })
                .collect();
            value_outcome(hooks)
        }
        "init.merge" => {
            let function = input.get("fn").and_then(Value::as_str).unwrap_or("");
            let document = input.get("document").unwrap_or(&Value::Null);
            match function {
                "withClaudeCodePostToolUse" => {
                    result_outcome(with_claude_code_post_tool_use(document))
                }
                "withCodexPostToolUse" => result_outcome(with_codex_post_tool_use(document)),
                "withCursorAfterFileEdit" => result_outcome(with_cursor_after_file_edit(document)),
                "withCopilotPostToolUse" => result_outcome(with_copilot_post_tool_use(document)),
                "withGeminiAfterTool" => result_outcome(with_gemini_after_tool(document)),
                "withDevinPostToolUse" => result_outcome(with_devin_post_tool_use(document)),
                _ => Err(format!("unknown init merge function {function}")),
            }
        }
        "init.constants" => {
            let keys = input
                .get("keys")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut output = Map::new();
            for key in keys {
                let key = key.as_str().unwrap_or("");
                let value = constant(key).ok_or_else(|| format!("unknown init constant {key}"))?;
                output.insert(key.to_owned(), value);
            }
            Ok(Outcome::Value {
                value: Value::Object(output),
            })
        }
        "session.start" => {
            let args = strings(input.get("args"));
            let read_error = input
                .get("read_error")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut read = || {
                if read_error {
                    Err(PortError::plain("stdin read failed"))
                } else {
                    Ok("{}\n".to_owned())
                }
            };
            let provider_result = input
                .get("provider_result")
                .and_then(Value::as_str)
                .unwrap_or("none");
            let provider_value = input.get("provider").cloned();
            let mut provider = || match provider_result {
                "value" => Ok(provider_value.clone()),
                "none" => Ok(None),
                "error" => Err(PortError::plain("stack context failed")),
                other => Err(PortError::plain(format!("unknown provider_result {other}"))),
            };
            value_outcome(run_session_start_with(&args, &mut read, &mut provider))
        }
        "prewrite.response" => prewrite_outcome(input),
        _ => Err(format!("unknown agent-hooks adapter op {op}")),
    }
}

#[test]
fn recorded_paths_ignore_host_path_syntax() {
    assert_eq!(normalize_recorded_path("/repo"), "/repo");
    assert_eq!(normalize_recorded_path(r"D:\repo"), "/repo");
}

#[test]
fn replays_the_agent_hooks_module_recording() {
    if let Err(failure) = replay(HOOKS, hooks_adapter) {
        panic!("{failure}");
    }
}

#[test]
fn covers_every_host_and_edit_path() {
    let recording: Value = serde_json::from_str(HOOKS).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let count = |needle: &str| {
        cases
            .iter()
            .filter(|case| case["input"]["op"].as_str() == Some(needle))
            .count()
    };
    assert_eq!(count("findingsForEdit"), 3);
    assert_eq!(count("host.parse"), 49);
    assert_eq!(count("host.respond"), 35);
    assert_eq!(count("json.insert"), 29);
    assert_eq!(count("json.remove"), 9);
    assert_eq!(count("init.merge"), 24);
    assert_eq!(count("pending.patches"), 3);
    assert_eq!(count("session.start"), 21);
    assert_eq!(count("prewrite.response"), 9);
}

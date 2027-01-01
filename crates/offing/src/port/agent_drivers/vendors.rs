//! Port of `src/agent-drivers/vendors.ts`.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use regex::Regex;
use serde_json::{Map, Value};

use crate::port::agent_drivers::contract::{AgentDriver, make_result, with_run_files};
use crate::port::agent_drivers::process::run_process;
use crate::port::agent_drivers::result::record;
use crate::port::agent_drivers::usage::read_metrics;
use crate::port::required::{CoreResult, JsError, js_number, js_trim};

pub const VENDOR_NAMES: [&str; 4] = ["claude", "codex", "gemini", "aider"];
const ACTION_CLAUDE_VERSION: &str = "2.1.330";
const PROPOSAL_SCHEMA: &str = r#"{"type":"object","additionalProperties":false,"required":["edits"],"properties":{"edits":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["path","content"],"properties":{"path":{"type":"string"},"content":{"type":"string"}}}}}}"#;

fn spec(name: &str) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    Some(match name {
        "claude" => ("claude", "2.1.330 to <2.2.0", &[]),
        "codex" => (
            "codex",
            "0.171.x (including 0.171.0-alpha.13.2)",
            &[".codex"],
        ),
        "gemini" => ("gemini", "0.71.x", &[".gemini", ".env"]),
        "aider" => (
            "aider",
            "0.86.x starting at 0.86.2",
            &[".aider.conf.yml", ".env"],
        ),
        _ => return None,
    })
}

/// Whether the vendor accepts the installed version.
pub fn accepts(name: &str, version: &str) -> bool {
    match name {
        "claude" => {
            let pattern = Regex::new(r"^2\.1\.[0-9]+$").expect("claude version regex");
            pattern.is_match(version)
                && version
                    .split('.')
                    .nth(2)
                    .and_then(|patch| patch.parse::<f64>().ok())
                    .is_some_and(|patch| patch >= 330.0)
        }
        "codex" => {
            let pattern = Regex::new(r"^0\.171\.[0-9]+$").expect("codex version regex");
            pattern.is_match(version) || version == "0.171.0-alpha.13.2"
        }
        "gemini" => Regex::new(r"^0\.71\.[0-9]+$")
            .expect("gemini version regex")
            .is_match(version),
        "aider" => {
            Regex::new(r"^0\.86\.[0-9]+$")
                .expect("aider version regex")
                .is_match(version)
                && version
                    .split('.')
                    .nth(2)
                    .and_then(|patch| patch.parse::<f64>().ok())
                    .is_some_and(|patch| patch >= 2.0)
        }
        _ => false,
    }
}

fn prompt_input(prompt_text: &str) -> Value {
    Value::String(prompt_text.to_owned())
}

/// The exact vendor invocation arguments and environment, with prompt contents read from disk by
/// the caller.
pub fn invoke_for(
    name: &str,
    prompt_file: &str,
    prompt_text: &str,
    input: &Value,
) -> CoreResult<Option<Value>> {
    let model = input.get("model").and_then(Value::as_str);
    let mut args: Vec<String> = Vec::new();
    let mut input_value: Option<Value> = None;
    let mut env: Option<Map<String, Value>> = None;
    match name {
        "claude" => {
            args.extend(
                [
                    "--print",
                    "--restricted",
                    "--strict-mcp-config",
                    "--mcp-config",
                    "{\"mcpServers\":{}}",
                    "--permission-mode",
                    "acceptEdits",
                    "--tools",
                    "Read,Glob,Grep,Edit,Write",
                    "--output-format",
                    "json",
                    "--no-session-persistence",
                ]
                .into_iter()
                .map(str::to_owned),
            );
            if let Some(model) = model.filter(|value| !value.is_empty()) {
                args.push("--model".into());
                args.push(model.to_owned());
            }
            if let Some(cost) = input
                .get("maxCostUsd")
                .and_then(|value| value.as_f64())
                .filter(|cost| *cost != 0.0 && !cost.is_nan())
            {
                args.push("--max-budget-usd".into());
                args.push(js_number(cost));
            }
            input_value = Some(prompt_input(prompt_text));
        }
        "codex" => {
            args.extend(
                [
                    "-a",
                    "never",
                    "exec",
                    "--ignore-user-config",
                    "--disable",
                    "hooks",
                    "--ephemeral",
                    "--sandbox",
                    "workspace-write",
                    "-C",
                    input
                        .get("worktreePath")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                    "-c",
                    "sandbox_workspace_write.writable_roots=[]",
                    "-c",
                    "sandbox_workspace_write.network_access=false",
                    "-c",
                    "sandbox_workspace_write.exclude_tmpdir_env_var=true",
                    "-c",
                    "sandbox_workspace_write.exclude_slash_tmp=true",
                ]
                .into_iter()
                .map(str::to_owned),
            );
            if let Some(model) = model.filter(|value| !value.is_empty()) {
                args.push("--model".into());
                args.push(model.to_owned());
            }
            args.push("--json".into());
            args.push("-".into());
            input_value = Some(prompt_input(prompt_text));
        }
        "gemini" => {
            args.extend(
                [
                    "--prompt",
                    "",
                    "--sandbox",
                    "--approval-mode",
                    "auto_edit",
                    "--extensions",
                    "",
                    "--output-format",
                    "json",
                ]
                .into_iter()
                .map(str::to_owned),
            );
            input_value = Some(prompt_input(prompt_text));
            env = Some(Map::from_iter([
                ("SANDBOX_MOUNTS".into(), Value::String(String::new())),
                (
                    "SEATBELT_PROFILE".into(),
                    Value::String("permissive-closed".into()),
                ),
            ]));
        }
        "aider" => {
            let parent = Path::new(prompt_file)
                .parent()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default();
            let join = |file: &str| Path::new(&parent).join(file).to_string_lossy().into_owned();
            args.extend([
                "--message-file".to_owned(),
                prompt_file.to_owned(),
                "--no-git".into(),
                "--no-gitignore".into(),
                "--no-suggest-shell-commands".into(),
                "--map-tokens".into(),
                "0".into(),
                "--input-history-file".into(),
                join("input-history"),
                "--chat-history-file".into(),
                join("chat-history"),
                "--no-auto-commits".into(),
                "--no-dirty-commits".into(),
                "--no-auto-lint".into(),
                "--no-auto-test".into(),
                "--no-stream".into(),
                "--no-check-update".into(),
                "--no-analytics".into(),
                "--disable-playwright".into(),
            ]);
            if let Some(allowed) = input.get("allowedPaths").and_then(Value::as_array) {
                for file in allowed.iter().filter_map(Value::as_str) {
                    args.push("--file".into());
                    args.push(file.to_owned());
                }
            }
        }
        _ => return Ok(None),
    }
    let mut invocation = Map::new();
    invocation.insert(
        "args".into(),
        Value::Array(args.into_iter().map(Value::String).collect()),
    );
    if let Some(input_value) = input_value {
        invocation.insert("input".into(), input_value);
    }
    if let Some(env) = env {
        invocation.insert("env".into(), Value::Object(env));
    }
    Ok(Some(Value::Object(invocation)))
}

fn version_regex() -> Regex {
    Regex::new(r"\b[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9_.]+)?\b").expect("version regex")
}

pub fn extract_version(text: &str) -> Option<String> {
    version_regex()
        .find(text)
        .map(|matched| matched.as_str().to_owned())
}

/// ```typescript
/// versionOf(binary: string): Promise<string | null>
/// ```
pub fn version_of(binary: &str) -> CoreResult<Option<String>> {
    let cwd = std::env::current_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let output = run_process(
        binary,
        &["--version".to_owned()],
        &serde_json::json!({"cwd": cwd, "timeoutMs": 5000}),
        false,
    )?;
    if output.get("exitCode").and_then(Value::as_f64) != Some(0.0) {
        return Ok(None);
    }
    let stdout = output.get("stdout").and_then(Value::as_str).unwrap_or("");
    let stderr = output.get("stderr").and_then(Value::as_str).unwrap_or("");
    Ok(extract_version(&format!("{stdout}{stderr}")))
}

/// ```typescript
/// changedFiles(cwd: string): Promise<string[]>
/// ```
pub fn changed_files(cwd: &str) -> CoreResult<Vec<String>> {
    // Local mirror of deferred src/migrate/worktree.ts git(...) until that package wires the seam.
    let output = std::process::Command::new("git")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "status",
            "--porcelain=v1",
            "--no-renames",
            "--untracked-files=all",
            "-z",
        ])
        .current_dir(cwd)
        .output()
        .map_err(|error| JsError::error(error.to_string()))?;
    if !output.status.success() {
        let stderr = js_trim(&String::from_utf8_lossy(&output.stderr)).to_owned();
        if !stderr.is_empty() {
            return Err(JsError::error(stderr));
        }
        return Err(JsError::error("git status failed"));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut files: Vec<String> = text
        .split('\0')
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.chars().skip(3).collect())
        .collect();
    files.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(files)
}

/// ```typescript
/// checkProjectConfig(root: string, filenames: readonly string[]): Promise<void>
/// ```
pub fn check_project_config(root: &str, filenames: &[String]) -> CoreResult<()> {
    for file in filenames {
        let found = std::fs::symlink_metadata(Path::new(root).join(file));
        match found {
            Ok(_) => {
                return Err(JsError::error(format!(
                    "Driver refused repository configuration at {file}. Review it before invoking a trusted command."
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(JsError::error(error.to_string())),
        }
    }
    Ok(())
}

pub type VersionOf = dyn Fn(&str) -> CoreResult<Option<String>> + Send + Sync;
pub type ProcessRun = dyn Fn(&str, &[String], &Value) -> CoreResult<Value> + Send + Sync;
pub type ChangedFiles = dyn Fn(&str) -> CoreResult<Vec<String>> + Send + Sync;

#[derive(Clone)]
pub struct VendorRuntime {
    pub version_of: Arc<VersionOf>,
    pub run_process: Arc<ProcessRun>,
    pub changed_files: Arc<ChangedFiles>,
}

impl VendorRuntime {
    pub fn real() -> Self {
        Self {
            version_of: Arc::new(version_of),
            run_process: Arc::new(|binary, args, options| {
                run_process(binary, args, options, false)
            }),
            changed_files: Arc::new(changed_files),
        }
    }
}

#[derive(Clone)]
pub struct VendorDriver {
    name: String,
    runtime: VendorRuntime,
}

impl VendorDriver {
    pub fn new(name: &str, runtime: VendorRuntime) -> Option<Self> {
        spec(name)?;
        Some(Self {
            name: name.to_owned(),
            runtime,
        })
    }

    fn binary(&self) -> &'static str {
        spec(&self.name).map(|spec| spec.0).unwrap_or("")
    }

    fn range(&self) -> &'static str {
        spec(&self.name).map(|spec| spec.1).unwrap_or("")
    }

    fn project_config(&self) -> &'static [&'static str] {
        spec(&self.name).map(|spec| spec.2).unwrap_or(&[])
    }
}

fn vendor_error(message: impl Into<String>) -> JsError {
    JsError::new("Error", message)
}

impl AgentDriver for VendorDriver {
    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> CoreResult<Option<String>> {
        (self.runtime.version_of)(self.binary())
    }

    fn detect(&self) -> CoreResult<bool> {
        Ok(self.version()?.is_some())
    }

    fn run(&self, input: &Value) -> CoreResult<Value> {
        let installed = self.version()?;
        let acceptable = installed
            .as_deref()
            .is_some_and(|version| accepts(&self.name, version));
        if !acceptable {
            return Err(vendor_error(format!(
                "{} {}; supported versions: {}.",
                self.binary(),
                installed.as_deref().unwrap_or("unavailable"),
                self.range()
            )));
        }
        let installed = installed.unwrap_or_default();
        let worktree = input
            .get("worktreePath")
            .and_then(Value::as_str)
            .unwrap_or("");
        let project_config: Vec<String> = self
            .project_config()
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        check_project_config(worktree, &project_config)?;
        with_run_files(input, |files| {
            let prompt_file = files
                .get("promptFile")
                .and_then(Value::as_str)
                .unwrap_or("");
            let prompt_text = std::fs::read_to_string(prompt_file)
                .map_err(|error| JsError::error(error.to_string()))?;
            let invocation = invoke_for(&self.name, prompt_file, &prompt_text, input)?
                .ok_or_else(|| vendor_error("Unknown driver."))?;
            let args: Vec<String> = invocation
                .get("args")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let mut env = files
                .get("env")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            if let Some(invocation_env) = invocation.get("env").and_then(Value::as_object) {
                for (key, value) in invocation_env {
                    env.insert(key.clone(), value.clone());
                }
            }
            let mut options = Map::new();
            options.insert("cwd".into(), Value::String(worktree.to_owned()));
            options.insert(
                "timeoutMs".into(),
                input.get("timeoutMs").cloned().unwrap_or(Value::Null),
            );
            if let Some(invocation_input) = invocation.get("input") {
                options.insert("input".into(), invocation_input.clone());
            }
            options.insert("env".into(), Value::Object(env));
            options.insert("outputLimit".into(), Value::from(1024 * 1024));
            let output = (self.runtime.run_process)(self.binary(), &args, &Value::Object(options))?;
            let stdout = output.get("stdout").and_then(Value::as_str).unwrap_or("");
            let metrics = read_metrics(&self.name, stdout)?;
            let changes = (self.runtime.changed_files)(worktree)?;
            let usage = metrics.get("usage").cloned().unwrap_or(Value::Null);
            let turns = metrics.get("turns").and_then(Value::as_f64);
            let mut result = make_result(
                &serde_json::json!({"name": self.name, "version": installed}),
                &output,
                Some(&changes),
                Some(&usage),
                turns,
            )?;
            let permitted: HashSet<String> = input
                .get("allowedPaths")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let blocked = changes.iter().any(|file| !permitted.contains(file));
            let mut output_object = output.as_object().cloned().unwrap_or_default();
            if blocked {
                output_object.insert("exitCode".into(), Value::from(1));
                if let Some(result_object) = result.as_object_mut() {
                    result_object.insert("status".into(), Value::String("blocked".into()));
                }
            }
            output_object.insert("result".into(), result);
            Ok(Value::Object(output_object))
        })
    }
}

pub fn vendor_driver(name: &str, runtime: VendorRuntime) -> Option<VendorDriver> {
    VendorDriver::new(name, runtime)
}

pub fn installed_drivers() -> Vec<VendorDriver> {
    VENDOR_NAMES
        .iter()
        .filter_map(|name| VendorDriver::new(name, VendorRuntime::real()))
        .collect()
}

pub fn installed_drivers_with(runtime: VendorRuntime) -> Vec<VendorDriver> {
    VENDOR_NAMES
        .iter()
        .filter_map(|name| VendorDriver::new(name, runtime.clone()))
        .collect()
}

fn parse_proposal_output(stdout: &str) -> Option<Map<String, Value>> {
    let parsed: Value = serde_json::from_str(stdout).ok()?;
    record(&parsed).cloned()
}

fn proposal_args(limit: &Value) -> Vec<String> {
    let turns = limit.get("turns").and_then(Value::as_f64).unwrap_or(0.0);
    let cost_cents = limit
        .get("costCents")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    [
        "--print",
        "--restricted",
        "--strict-mcp-config",
        "--mcp-config",
        "{\"mcpServers\":{}}",
        "--tools",
        "",
        "--disallowedTools",
        "mcp__*",
        "--no-session-persistence",
        "--output-format",
        "json",
        "--json-schema",
        PROPOSAL_SCHEMA,
        "--max-turns",
        &js_number(turns),
        "--max-budget-usd",
        &js_number(cost_cents / 100.0),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// ```typescript
/// proposeClaudeEdits(prompt: string, limit: Limits, key: string, path: string | undefined)
/// ```
pub fn propose_claude_edits(
    prompt: &str,
    limit: &Value,
    key: &str,
    path: Option<&str>,
) -> CoreResult<Option<Value>> {
    let started = Instant::now();
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let directory = std::env::temp_dir().join(format!(
        "offing-action-claude-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).map_err(|error| JsError::error(error.to_string()))?;
    let directory_text = directory.to_string_lossy().into_owned();
    let wall_time_ms = limit
        .get("wallTimeMs")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let mut env = Map::new();
    if let Some(path) = path.filter(|value| !value.is_empty()) {
        env.insert("PATH".into(), Value::String(path.to_owned()));
    }
    env.insert("HOME".into(), Value::String(directory_text.clone()));
    let base_options = serde_json::json!({
        "cwd": directory_text,
        "replaceEnv": true,
        "env": Value::Object(env.clone()),
        "timeoutMs": 5000.0_f64.min(wall_time_ms),
    });
    let result = (|| -> CoreResult<Option<Value>> {
        let version = run_process("claude", &["--version".to_owned()], &base_options, false)?;
        let version_text = version.get("stdout").and_then(Value::as_str).unwrap_or("");
        let version_match = extract_version(version_text);
        if version.get("exitCode").and_then(Value::as_f64) != Some(0.0)
            || version_match.as_deref() != Some(ACTION_CLAUDE_VERSION)
        {
            return Ok(Some(
                serde_json::json!({"stop": "install-pinned-claude-code"}),
            ));
        }
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        if elapsed >= wall_time_ms {
            return Ok(None);
        }
        let mut api_env = env;
        api_env.insert("ANTHROPIC_API_KEY".into(), Value::String(key.to_owned()));
        let remaining = wall_time_ms - elapsed.ceil();
        let options = serde_json::json!({
            "cwd": directory_text,
            "replaceEnv": true,
            "env": Value::Object(api_env),
            "timeoutMs": 1.0_f64.max(remaining),
            "input": prompt,
            "outputLimit": 256 * 1024,
        });
        let output = run_process("claude", &proposal_args(limit), &options, false)?;
        if output.get("exitCode").and_then(Value::as_f64) != Some(0.0) {
            return Ok(None);
        }
        let stdout = output.get("stdout").and_then(Value::as_str).unwrap_or("");
        let Some(raw) = parse_proposal_output(stdout) else {
            return Ok(None);
        };
        if raw.get("subtype").and_then(Value::as_str) != Some("success")
            || raw.get("is_error").and_then(Value::as_bool) != Some(false)
        {
            return Ok(None);
        }
        let details = read_metrics("claude", stdout)?;
        let result = make_result(
            &serde_json::json!({"name": "claude", "version": ACTION_CLAUDE_VERSION}),
            &output,
            Some(&[]),
            details.get("usage"),
            details.get("turns").and_then(Value::as_f64),
        )?;
        let mut response = Map::new();
        if let Some(edits) = raw
            .get("structured_output")
            .and_then(record)
            .and_then(|output| output.get("edits"))
        {
            response.insert("edits".into(), edits.clone());
        }
        response.insert("result".into(), result);
        Ok(Some(Value::Object(response)))
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

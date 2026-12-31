//! Port of `src/init-hooks.ts`.

use crate::port::agent_instructions::{agent_file_error, render_diff};
use crate::port::i18n;
use crate::port::offing_error::{
    PortError, PortResult, js_join, js_resolve, js_trim, js_truthy, severity_text,
};
use crate::types::Severity;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

pub const HOOK_BEGIN: &str = "# >>> offing pre-push >>>";
pub const HOOK_END: &str = "# <<< offing pre-push <<<";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookBlock {
    pub text: String,
    pub change: String,
}

pub fn hook_block(gate: &Severity, chain: bool) -> String {
    let gate = severity_text(gate);
    let mut lines = vec![HOOK_BEGIN.to_string()];
    if chain {
        lines.push("offing_input=$(cat)".into());
    }
    lines.extend([
        "# Managed by `offing init --hooks`. Bypass once with `git push --no-verify` or `OFFING_SKIP=1 git push`.".into(),
        "if [ -z \"$OFFING_SKIP\" ]; then".into(),
        format!("  npx --no-install offing scan . --fail-on {gate} --format compact"),
        "  offing_status=$?".into(),
        "  if [ \"$offing_status\" -eq 1 ]; then".into(),
        format!(
            "    echo \"Offing found a lifecycle risk at or above \\\"{gate}\\\". Push blocked; bypass with --no-verify or OFFING_SKIP=1.\" >&2"
        ),
        "    exit 1".into(),
        "  fi".into(),
        "fi".into(),
    ]);
    if chain {
        lines.extend([
            "offing_repo_hook=\"$(git rev-parse --git-common-dir 2>/dev/null)/hooks/pre-push\""
                .into(),
            "if [ -x \"$offing_repo_hook\" ]; then".into(),
            "  printf '%s\\n' \"$offing_input\" | \"$offing_repo_hook\" \"$@\" || exit $?".into(),
            "fi".into(),
        ]);
    }
    lines.push(HOOK_END.into());
    lines.join("\n")
}

pub fn with_hook_block(existing: Option<&str>, gate: &Severity, chain: bool) -> HookBlock {
    let block = hook_block(gate, chain);
    let existing = existing.filter(|text| !js_trim(text).is_empty());
    let Some(existing) = existing else {
        return HookBlock {
            text: format!("#!/bin/sh\n\n{block}\n"),
            change: "created".into(),
        };
    };
    let begin = existing.find(HOOK_BEGIN);
    let end = existing.find(HOOK_END);
    if let (Some(begin), Some(end)) = (begin, end)
        && end > begin
    {
        let text = format!(
            "{}{}{}",
            &existing[..begin],
            block,
            &existing[end + HOOK_END.len()..]
        );
        let change = if text == existing {
            "unchanged"
        } else {
            "updated"
        };
        return HookBlock {
            text,
            change: change.into(),
        };
    }
    HookBlock {
        text: existing.to_string(),
        change: "added".into(),
    }
}

fn read_optional(path: &str) -> PortResult<Option<String>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PortError::plain(format!("{error}: {path}"))),
    }
}

fn exists(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitHooksOptions {
    pub root: String,
    pub gate: Severity,
    pub dry_run: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitHooksResult {
    pub change: String,
    pub file: String,
    pub written: bool,
    pub diff: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

fn git_path(root: &str) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "hooks"])
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = js_trim(&String::from_utf8_lossy(&output.stdout)).to_string();
    Some(js_resolve(&[root, &text]))
}

fn managed(change: &str, file: &str, manager: &str, snippet: String) -> InitHooksResult {
    InitHooksResult {
        change: change.into(),
        file: file.into(),
        written: false,
        diff: String::new(),
        manager: Some(manager.into()),
        snippet: Some(snippet),
    }
}

/// Installs the Offing pre-push block, leaving hook managers and foreign hooks alone.
pub fn init_hooks(options: &InitHooksOptions) -> PortResult<InitHooksResult> {
    let root = js_resolve(&[&options.root]);
    let info = std::fs::symlink_metadata(&root).ok();
    if !info.is_some_and(|info| info.file_type().is_dir()) {
        let message = i18n::t("{path} is not a directory.", Some(&json!({ "path": root })));
        return Err(agent_file_error(message));
    }
    let gate = severity_text(&options.gate);
    let command = format!("npx --no-install offing scan . --fail-on {gate} --format compact");
    if exists(&js_resolve(&[&root, ".husky"])) {
        return Ok(managed("managed", ".husky/pre-push", "husky", command));
    }
    for name in [
        "lefthook.yml",
        "lefthook.yaml",
        ".lefthook.yml",
        ".lefthook.yaml",
    ] {
        if exists(&js_resolve(&[&root, name])) {
            let snippet = format!("pre-push:\n  commands:\n    offing:\n      run: {command}");
            return Ok(managed("managed", name, "lefthook", snippet));
        }
    }
    let Some(hooks_directory) = git_path(&root) else {
        let message = i18n::t(
            "{path} is not inside a Git repository, so there is no hook to install.",
            Some(&json!({ "path": root })),
        );
        return Err(agent_file_error(message));
    };
    let path = js_resolve(&[&hooks_directory, "pre-push"]);
    let file = ".git/hooks/pre-push";
    let before = read_optional(&path)?;
    let update = with_hook_block(before.as_deref(), &options.gate, false);
    if update.change == "added" {
        return Err(agent_file_error(format!(
            "{path} already exists and is not managed by Offing, so it was not changed. Add this line to it yourself:\n  {command}"
        )));
    }
    let diff = if update.change == "unchanged" {
        String::new()
    } else {
        render_diff(file, before.as_deref().unwrap_or(""), &update.text)
    };
    if update.change == "unchanged" || options.dry_run {
        return Ok(InitHooksResult {
            change: update.change,
            file: file.into(),
            written: false,
            diff,
            manager: None,
            snippet: None,
        });
    }
    if let Some(parent) = Path::new(&path).parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| PortError::plain(format!("{error}: {}", parent.display())))?;
    }
    std::fs::write(&path, update.text.as_bytes())
        .map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    }
    Ok(InitHooksResult {
        change: update.change,
        file: file.into(),
        written: true,
        diff,
        manager: None,
        snippet: None,
    })
}

fn env_string<'a>(env: &'a Value, key: &str) -> Option<&'a str> {
    env.get(key).and_then(Value::as_str)
}

fn access_executable(path: &str) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        true
    }
}

fn host_detected(host: &Value, root: &str, env: &Value, home: &str) -> bool {
    let mut markers: Vec<String> = Vec::new();
    if let Some(items) = host.get("markers").and_then(Value::as_array) {
        for marker in items {
            if let Some(marker) = marker.as_str() {
                markers.push(js_join(&[root, marker]));
                markers.push(js_join(&[home, marker]));
            }
        }
    }
    let adapter_id = host
        .get("adapter")
        .and_then(|adapter| adapter.get("id"))
        .and_then(Value::as_str);
    if adapter_id == Some("codex")
        && let Some(value) = env.get("CODEX_HOME").filter(|value| js_truthy(value))
    {
        markers.push(value.as_str().unwrap_or("").to_string());
    }
    if adapter_id == Some("claude-code")
        && let Some(value) = env
            .get("CLAUDE_CONFIG_DIR")
            .filter(|value| js_truthy(value))
    {
        markers.push(value.as_str().unwrap_or("").to_string());
    }
    if markers.iter().any(|marker| exists(marker)) {
        return true;
    }
    let extensions: Vec<String> = if cfg!(windows) {
        let value = match env.get("PATHEXT") {
            Some(Value::String(value)) => value.clone(),
            Some(Value::Null) | None => ".EXE;.CMD;.BAT".into(),
            Some(other) => other.as_str().unwrap_or("").to_string(),
        };
        value.split(';').map(str::to_string).collect()
    } else {
        vec![String::new()]
    };
    let mut binaries = Vec::new();
    if let Some(items) = host.get("binaries").and_then(Value::as_array) {
        for name in items {
            if let Some(name) = name.as_str() {
                for extension in &extensions {
                    binaries.push(format!("{name}{extension}"));
                }
            }
        }
    }
    let delimiter = if cfg!(windows) { ';' } else { ':' };
    let path = env_string(env, "PATH").unwrap_or("");
    for directory in path
        .split(delimiter)
        .filter(|directory| !directory.is_empty())
    {
        for binary in &binaries {
            if access_executable(&js_join(&[directory, binary])) {
                return true;
            }
        }
    }
    false
}

fn process_env() -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

/// Host detection only inspects paths. It never runs an agent or uses home paths as write targets.
pub fn detected_hook_hosts(
    hosts: &[Value],
    root: &str,
    env: Option<&Value>,
    home: Option<&str>,
) -> Vec<Value> {
    let owned_env;
    let env = match env {
        Some(env) => env,
        None => {
            owned_env = process_env();
            &owned_env
        }
    };
    let home = home
        .map(str::to_string)
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_default();
    hosts
        .iter()
        .filter(|host| host_detected(host, root, env, &home))
        .cloned()
        .collect()
}

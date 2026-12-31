//! Port of `src/init-personal.ts`.

use crate::port::agent_instructions::{agent_file_error, render_diff};
use crate::port::init_hooks::{HookBlock, with_hook_block};
use crate::port::offing_error::{
    PortError, PortResult, js_join, js_resolve, js_trim, severity_text,
};
use crate::types::Severity;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitPersonalOptions {
    pub gate: Severity,
    pub dry_run: bool,
    pub env: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitPersonalResult {
    pub change: String,
    pub written: bool,
    pub config_file: String,
    pub hooks_directory: String,
    pub diff: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalPaths {
    pub home: String,
    pub config_file: String,
    pub hooks_directory: String,
    pub hook_file: String,
}

#[derive(Clone, Debug)]
pub struct PersonalWrite {
    pub paths: PersonalPaths,
    pub config: String,
    pub hook_text: String,
    pub summary: String,
}

fn env_value<'a>(env: &'a Value, key: &str) -> Option<&'a str> {
    env.get(key).and_then(Value::as_str)
}

fn home_directory(env: &Value) -> String {
    env_value(env, "HOME")
        .or_else(|| env_value(env, "USERPROFILE"))
        .map(str::to_string)
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_default()
}

fn read_optional(path: &str) -> PortResult<Option<String>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PortError::plain(format!("{error}: {path}"))),
    }
}

fn apply_env(command: &mut Command, env: &Value) {
    command.env_clear();
    if let Some(object) = env.as_object() {
        for (key, value) in object {
            if let Some(value) = value.as_str() {
                command.env(key, value);
            }
        }
    }
}

fn global_hooks_path(env: &Value) -> Option<String> {
    let mut command = Command::new("git");
    command.args(["config", "--global", "--get", "core.hooksPath"]);
    apply_env(&mut command, env);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = js_trim(&String::from_utf8_lossy(&output.stdout)).to_string();
    if text.is_empty() { None } else { Some(text) }
}

pub fn personal_directory(env: &Value) -> String {
    let home = home_directory(env);
    let base = match env_value(env, "XDG_CONFIG_HOME") {
        Some(value) => value.to_string(),
        None => js_join(&[&home, ".config"]),
    };
    js_join(&[&base, "offing"])
}

/// True once `offing init --personal` has written the global config.
pub fn has_personal_config(env: Option<&Value>) -> PortResult<bool> {
    let owned;
    let env = match env {
        Some(env) => env,
        None => {
            owned = process_env();
            &owned
        }
    };
    let path = js_join(&[&personal_directory(env), "config.json"]);
    Ok(read_optional(&path)?.is_some())
}

fn personal_paths(env: &Value) -> PersonalPaths {
    let home = home_directory(env);
    let base = personal_directory(env);
    let hooks_directory = js_join(&[&base, "git-hooks"]);
    PersonalPaths {
        home,
        config_file: js_join(&[&base, "config.json"]),
        hook_file: js_join(&[&hooks_directory, "pre-push"]),
        hooks_directory,
    }
}

pub fn assert_hooks_path_free(
    current: Option<&str>,
    paths: &PersonalPaths,
    gate: &Severity,
) -> PortResult<()> {
    let Some(current) = current else {
        return Ok(());
    };
    if js_resolve(&[&paths.home, current]) == js_resolve(&[&paths.hooks_directory]) {
        return Ok(());
    }
    Err(agent_file_error(format!(
        "Git already uses {current} as the global hooks path, so it was not changed. Add `npx --no-install offing scan . --fail-on {} --format compact` to the pre-push hook there yourself.",
        severity_text(gate)
    )))
}

pub fn assert_hook_managed(hook: &HookBlock, hook_file: &str) -> PortResult<()> {
    if hook.change == "added" {
        return Err(agent_file_error(format!(
            "{hook_file} already exists and is not managed by Offing, so it was not changed."
        )));
    }
    Ok(())
}

pub fn personal_diff(
    paths: &PersonalPaths,
    hook: &HookBlock,
    hook_before: Option<&str>,
    config_before: Option<&str>,
    config: &str,
) -> String {
    let mut parts = Vec::new();
    if hook.change != "unchanged" {
        parts.push(render_diff(
            &paths.hook_file,
            hook_before.unwrap_or(""),
            &hook.text,
        ));
    }
    if config_before != Some(config) {
        parts.push(render_diff(
            &paths.config_file,
            config_before.unwrap_or(""),
            config,
        ));
    }
    parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn personal_change(unchanged: bool, hook_before: Option<&str>) -> String {
    if unchanged {
        "unchanged".into()
    } else if hook_before.is_none() {
        "created".into()
    } else {
        "updated".into()
    }
}

pub fn write_personal(
    write: &PersonalWrite,
    env: &Value,
    confirm: Option<&dyn Fn(&str) -> bool>,
) -> PortResult<bool> {
    let Some(confirm) = confirm else {
        return Ok(false);
    };
    if !confirm(&write.summary) {
        return Ok(false);
    }
    let paths = &write.paths;
    std::fs::create_dir_all(&paths.hooks_directory)
        .map_err(|error| PortError::plain(format!("{error}: {}", paths.hooks_directory)))?;
    std::fs::write(&paths.config_file, write.config.as_bytes())
        .map_err(|error| PortError::plain(format!("{error}: {}", paths.config_file)))?;
    std::fs::write(&paths.hook_file, write.hook_text.as_bytes())
        .map_err(|error| PortError::plain(format!("{error}: {}", paths.hook_file)))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&paths.hook_file, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| PortError::plain(format!("{error}: {}", paths.hook_file)))?;
    }
    let mut command = Command::new("git");
    command.args([
        "config",
        "--global",
        "core.hooksPath",
        &paths.hooks_directory,
    ]);
    apply_env(&mut command, env);
    let output = command
        .output()
        .map_err(|error| PortError::plain(format!("Command failed: git config: {error}")))?;
    if !output.status.success() {
        let stderr = js_trim(&String::from_utf8_lossy(&output.stderr)).to_string();
        return Err(PortError::plain(format!(
            "Command failed: git config --global core.hooksPath {}\n{stderr}",
            paths.hooks_directory
        )));
    }
    Ok(true)
}

fn process_env() -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

/// Writes a global config and pre-push hook, then points `core.hooksPath` at it.
pub fn init_personal(
    options: &InitPersonalOptions,
    confirm: Option<&dyn Fn(&str) -> bool>,
) -> PortResult<InitPersonalResult> {
    let owned_env;
    let env = match &options.env {
        Some(env) => env,
        None => {
            owned_env = process_env();
            &owned_env
        }
    };
    let paths = personal_paths(env);
    let current = global_hooks_path(env);
    assert_hooks_path_free(current.as_deref(), &paths, &options.gate)?;

    let hook_before = read_optional(&paths.hook_file)?;
    let hook = with_hook_block(hook_before.as_deref(), &options.gate, true);
    assert_hook_managed(&hook, &paths.hook_file)?;
    let config_before = read_optional(&paths.config_file)?;
    let config = format!(
        "{{\n  \"failOn\": \"{}\"\n}}\n",
        severity_text(&options.gate)
    );
    let unchanged = hook.change == "unchanged"
        && config_before.as_deref() == Some(config.as_str())
        && current.is_some();

    let mut result = InitPersonalResult {
        change: personal_change(unchanged, hook_before.as_deref()),
        written: false,
        config_file: paths.config_file.clone(),
        hooks_directory: paths.hooks_directory.clone(),
        diff: if unchanged {
            String::new()
        } else {
            personal_diff(
                &paths,
                &hook,
                hook_before.as_deref(),
                config_before.as_deref(),
                &config,
            )
        },
    };
    if unchanged || options.dry_run {
        return Ok(result);
    }

    let summary = format!(
        "Write {} and {}, and run `git config --global core.hooksPath {}`. Every repository on this machine will then run the Offing pre-push hook.",
        paths.config_file, paths.hook_file, paths.hooks_directory
    );
    let written = write_personal(
        &PersonalWrite {
            paths,
            config,
            hook_text: hook.text,
            summary,
        },
        env,
        confirm,
    )?;
    if written {
        result.written = true;
    } else {
        result.change = "declined".into();
    }
    Ok(result)
}

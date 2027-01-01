//! Port of `src/init-agents.ts`.

use crate::port::agent_hooks::json_edit::{HookJson, insert_hook, json_deep_equal, remove_hook};
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::agent_instructions::{
    SectionUpdate, agent_file_error, render_diff, with_agent_section,
};
use crate::port::i18n;
use crate::port::offing_error::{PortError, PortResult, js_join, js_json_parse, js_resolve};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;

pub const CLAUDE_CODE_SETTINGS_FILE: &str = ".claude/settings.json";
pub const CLAUDE_CODE_HOOK_MATCHER: &str = "Write|Edit|MultiEdit";
pub const CLAUDE_CODE_HOOK_COMMAND: &str = "offing hook claude-code";

pub const CODEX_HOOKS_FILE: &str = ".codex/hooks.json";
pub const CODEX_HOOK_MATCHER: &str = "apply_patch";
pub const CODEX_HOOK_COMMAND: &str = "offing hook codex";

pub const CURSOR_HOOKS_FILE: &str = ".cursor/hooks.json";
pub const CURSOR_RULES_FILE: &str = ".cursor/rules/offing.mdc";
pub const CURSOR_HOOK_COMMAND: &str = "offing hook cursor";
pub const CURSOR_RULE_PREFIX: &str =
    "---\ndescription: Check a dependency with Offing before adding it\nalwaysApply: true\n---\n\n";

pub const GEMINI_SETTINGS_FILE: &str = ".gemini/settings.json";
pub const GEMINI_HOOK_MATCHER: &str = "write_file|replace";
pub const GEMINI_HOOK_COMMAND: &str = "npx --no-install offing hook gemini";
pub const GEMINI_HOOK_TIMEOUT_MS: u64 = 60_000;

pub const COPILOT_HOOKS_FILE: &str = ".github/hooks/offing.json";
pub const COPILOT_HOOK_MATCHER: &str = "create|edit";
pub const COPILOT_HOOK_COMMAND: &str = "npx --no-install offing hook copilot";
pub const COPILOT_HOOK_TIMEOUT_SEC: u64 = 60;

pub const CLINE_HOOKS_FILE: &str = ".clinerules/hooks/PostToolUse";
pub const CLINE_HOOK_COMMAND: &str = "npx --no-install offing hook cline";
pub const CLINE_HOOK_SCRIPT: &str = "#!/usr/bin/env bash\n# Offing checks the file Cline's PostToolUse payload names; it only prints and never edits files.\nexec npx --no-install offing hook cline\n";

pub const DEVIN_HOOKS_FILE: &str = ".devin/hooks.v1.json";
pub const DEVIN_HOOK_MATCHER: &str = "^(write|edit|apply_patch)$";
pub const DEVIN_HOOK_COMMAND: &str = "npx --no-install offing hook devin";
pub const DEVIN_HOOK_TIMEOUT_SEC: u64 = 60;

const NO_OP_SCRIPT: &str = "#!/usr/bin/env bash\n";
const CLINE_SESSION_FILE: &str = ".clinerules/hooks/TaskStart";

pub type AgentFileName = String;
pub type InitClaudeHooksOptions = SetupOptions;
pub type InitCodexHooksOptions = SetupOptions;
pub type InitCursorHooksOptions = SetupOptions;
pub type InitGeminiHooksOptions = SetupOptions;
pub type InitCopilotHooksOptions = SetupOptions;
pub type InitClineHooksOptions = SetupOptions;
pub type InitDevinHooksOptions = SetupOptions;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitAgentsResult {
    pub file: String,
    pub change: String,
    pub written: bool,
    pub diff: String,
}

pub type InitClaudeHooksResult = InitAgentsResult;
pub type InitCodexHooksResult = InitAgentsResult;
pub type InitGeminiHooksResult = InitAgentsResult;
pub type InitCopilotHooksResult = InitAgentsResult;
pub type InitClineHooksResult = InitAgentsResult;
pub type InitDevinHooksResult = InitAgentsResult;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitCursorHooksResult {
    pub hooks: InitClaudeHooksResult,
    pub rule: InitAgentsResult,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitAgentsOptions {
    pub root: String,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}

pub type AgentUpdateFn = fn(Option<&str>) -> PortResult<SectionUpdate>;

#[derive(Clone, Default)]
pub struct AgentFileOptions {
    pub dry_run: bool,
    pub create_prefix: Option<String>,
    pub update: Option<AgentUpdateFn>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsMerge {
    pub settings: Map<String, Value>,
    pub change: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HooksMerge {
    pub hooks: Map<String, Value>,
    pub change: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentMerge {
    pub document: Map<String, Value>,
    pub change: String,
}

fn object_value(entries: Vec<(&str, Value)>) -> Map<String, Value> {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    map
}

fn text(value: &str) -> Value {
    Value::String(value.to_string())
}

fn command_hook(command: &str, timeout_key: &str, timeout: u64) -> Value {
    Value::Object(object_value(vec![
        ("type", text("command")),
        ("command", text(command)),
        (timeout_key, json!(timeout)),
    ]))
}

fn grouped_entry(
    matcher: &str,
    command: &str,
    timeout_key: &str,
    timeout: u64,
) -> Map<String, Value> {
    object_value(vec![
        ("matcher", text(matcher)),
        (
            "hooks",
            Value::Array(vec![command_hook(command, timeout_key, timeout)]),
        ),
    ])
}

fn claude_hook_spec(event: &str) -> HookJson {
    HookJson::new(
        event,
        grouped_entry(
            CLAUDE_CODE_HOOK_MATCHER,
            CLAUDE_CODE_HOOK_COMMAND,
            "timeout",
            60,
        ),
    )
}

fn codex_hook_spec(event: &str) -> HookJson {
    HookJson::new(
        event,
        grouped_entry(CODEX_HOOK_MATCHER, CODEX_HOOK_COMMAND, "timeout", 60),
    )
}

fn session_spec(host: &str, phase: &str) -> HookJson {
    let command = format!("offing hook session-{phase} {host}");
    let suffix = if phase == "start" { "Start" } else { "End" };
    match host {
        "cursor" => HookJson::new(
            format!("session{suffix}"),
            object_value(vec![("command", text(&command))]),
        ),
        "copilot" => HookJson::new(
            format!("session{suffix}"),
            object_value(vec![("type", text("command")), ("command", text(&command))]),
        ),
        "gemini" => HookJson::new(
            format!("Session{suffix}"),
            object_value(vec![(
                "hooks",
                Value::Array(vec![Value::Object(object_value(vec![
                    (
                        "name",
                        text(if phase == "start" {
                            "offing-stack-context"
                        } else {
                            "offing-session-end"
                        }),
                    ),
                    ("type", text("command")),
                    ("command", text(&command)),
                ]))]),
            )]),
        ),
        "devin" => {
            let mut spec = HookJson::new(
                format!("Session{suffix}"),
                object_value(vec![(
                    "hooks",
                    Value::Array(vec![Value::Object(object_value(vec![
                        ("type", text("command")),
                        ("command", text(&command)),
                    ]))]),
                )]),
            );
            spec.wrapped = Some(false);
            spec
        }
        _ => HookJson::new(
            format!("Session{suffix}"),
            object_value(vec![(
                "hooks",
                Value::Array(vec![Value::Object(object_value(vec![
                    ("type", text("command")),
                    ("command", text(&command)),
                ]))]),
            )]),
        ),
    }
}

struct HookPatterns {
    claude: Regex,
    codex: Regex,
    cursor: Regex,
    gemini: Regex,
    copilot: Regex,
    devin: Regex,
}

static HOOK_PATTERNS: LazyLock<HookPatterns> = LazyLock::new(|| {
    let pattern = |host: &str| {
        Regex::new(&format!(r"\boffing(?:-deprecation)?\b.*\bhook\s+{host}\b"))
            .expect("host hook command pattern must compile")
    };
    HookPatterns {
        claude: pattern("claude-code"),
        codex: pattern("codex"),
        cursor: pattern("cursor"),
        gemini: pattern("gemini"),
        copilot: pattern("copilot"),
        devin: pattern("devin"),
    }
});

fn matches_offing_hook(host: &str, command: &str) -> bool {
    let regex = match host {
        "claude-code" => &HOOK_PATTERNS.claude,
        "codex" => &HOOK_PATTERNS.codex,
        "cursor" => &HOOK_PATTERNS.cursor,
        "gemini" => &HOOK_PATTERNS.gemini,
        "copilot" => &HOOK_PATTERNS.copilot,
        "devin" => &HOOK_PATTERNS.devin,
        _ => return false,
    };
    regex.is_match(command)
}

fn has_offing_grouped_hook(entries: &[Value], host: &str) -> bool {
    entries.iter().any(|entry| {
        let Some(entry) = entry.as_object() else {
            return false;
        };
        let Some(hooks) = entry.get("hooks").and_then(Value::as_array) else {
            return false;
        };
        hooks.iter().any(|hook| {
            hook.as_object()
                .and_then(|hook| hook.get("command"))
                .and_then(Value::as_str)
                .is_some_and(|command| matches_offing_hook(host, command))
        })
    })
}

fn has_offing_cursor_hook(entries: &[Value]) -> bool {
    entries.iter().any(|entry| {
        entry
            .as_object()
            .and_then(|entry| entry.get("command"))
            .and_then(Value::as_str)
            .is_some_and(|command| matches_offing_hook("cursor", command))
    })
}

fn is_offing_copilot_entry(entry: &Value) -> bool {
    let Some(entry) = entry.as_object() else {
        return false;
    };
    ["command", "bash", "powershell"].iter().any(|key| {
        entry
            .get(*key)
            .and_then(Value::as_str)
            .is_some_and(|command| matches_offing_hook("copilot", command))
    })
}

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

fn read(path: &str) -> PortResult<Option<String>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PortError::plain(format!("{error}: {path}"))),
    }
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

fn relative_inside(root: &str, target: &str) -> String {
    crate::port::paths::relative_posix(root, target).unwrap_or_default()
}

/// Refuses a file that is, or sits under, a link pointing outside the repository.
pub fn assert_inside(root: &str, path: &str) -> PortResult<()> {
    let mut existing = path.to_string();
    loop {
        match std::fs::symlink_metadata(&existing) {
            Ok(_) => break,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let parent = dirname(&existing);
                if parent == existing {
                    return Ok(());
                }
                existing = parent;
            }
            Err(error) => {
                return Err(PortError::plain(format!("{error}: {existing}")));
            }
        }
    }
    let target = std::fs::canonicalize(&existing)
        .map_err(|error| PortError::plain(format!("{error}: {existing}")))?
        .to_string_lossy()
        .into_owned();
    let real_root = std::fs::canonicalize(root)
        .map_err(|error| PortError::plain(format!("{error}: {root}")))?
        .to_string_lossy()
        .into_owned();
    let inside = relative_inside(&real_root, &target);
    if inside.starts_with("..") || inside.split('/').next() == Some("..") {
        let message = i18n::t(
            "{path} is a link to a file outside the repository, so it was not changed.",
            Some(&json!({ "path": path })),
        );
        return Err(agent_file_error(message));
    }
    Ok(())
}

fn write_file(path: &str, content: &str, mode: Option<u32>) -> PortResult<()> {
    #[cfg(unix)]
    let options = {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        if let Some(mode) = mode {
            options.mode(mode);
        }
        options
    };
    #[cfg(not(unix))]
    let options = {
        let _ = mode;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        options
    };
    let mut file = options
        .open(path)
        .map_err(|error| PortError::plain(format!("{error}: {path}")))?;
    file.write_all(content.as_bytes())
        .map_err(|error| PortError::plain(format!("{error}: {path}")))
}

fn create_parent(path: &str) -> PortResult<()> {
    if let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| PortError::plain(format!("{error}: {}", parent.display())))?;
    }
    Ok(())
}

/// Adds or refreshes the Offing section in one file under `root`, creating the file and its folders when needed.
pub fn update_agent_file(
    root: &str,
    file: &str,
    options: &AgentFileOptions,
) -> PortResult<InitAgentsResult> {
    let path = js_join(&[root, file]);
    assert_inside(root, &path)?;
    let before = read(&path)?;
    let update = match options.update {
        Some(update) => update(before.as_deref())?,
        None => with_agent_section(before.as_deref())?,
    };
    let text = if update.change == "created"
        && let Some(prefix) = &options.create_prefix
    {
        format!("{prefix}{}", update.text)
    } else {
        update.text
    };
    let diff = if update.change == "unchanged" {
        String::new()
    } else {
        render_diff(file, before.as_deref().unwrap_or(""), &text)
    };
    if update.change == "unchanged" || options.dry_run {
        return Ok(InitAgentsResult {
            file: file.to_string(),
            change: update.change,
            written: false,
            diff,
        });
    }
    create_parent(&path)?;
    write_file(&path, &text, None)?;
    Ok(InitAgentsResult {
        file: file.to_string(),
        change: update.change,
        written: true,
        diff,
    })
}

fn unchanged(file: &str) -> InitAgentsResult {
    InitAgentsResult {
        file: file.to_string(),
        change: "unchanged".into(),
        written: false,
        diff: String::new(),
    }
}

fn hook_file_result<F>(
    options: &InitClaudeHooksOptions,
    file: &str,
    update: F,
    mode: Option<u32>,
) -> PortResult<InitAgentsResult>
where
    F: FnOnce(Option<&str>) -> PortResult<Option<String>>,
{
    let root = js_resolve(&[&options.root]);
    let info = std::fs::symlink_metadata(&root).ok();
    if !info.is_some_and(|info| info.file_type().is_dir()) {
        let message = i18n::t("{path} is not a directory.", Some(&json!({ "path": root })));
        return Err(agent_file_error(message));
    }
    let path = js_join(&[&root, file]);
    assert_inside(&root, &path)?;
    let before = read(&path)?;
    let Some(text) = update(before.as_deref())? else {
        return Ok(unchanged(file));
    };
    if Some(text.as_str()) == before.as_deref() {
        return Ok(unchanged(file));
    }
    let change = if options.remove {
        "removed"
    } else if before.is_none() {
        "created"
    } else {
        "updated"
    };
    let diff = render_diff(file, before.as_deref().unwrap_or(""), &text);
    if !options.dry_run {
        create_parent(&path)?;
        write_file(&path, &text, mode)?;
    }
    Ok(InitAgentsResult {
        file: file.to_string(),
        change: change.to_string(),
        written: !options.dry_run,
        diff,
    })
}

fn parse_hooks_json(text: &str, file: &str) -> PortResult<Value> {
    js_json_parse(text)
        .map_err(|_| agent_file_error(format!("{file} is not valid JSON, so it was not changed.")))
}

fn with_managed_hook(text: &str, file: &str, spec: &HookJson) -> PortResult<String> {
    let document = parse_hooks_json(text, file)?;
    let scope = if document.is_object() && !spec.wrapped_false() {
        document.get("hooks")
    } else {
        Some(&document)
    };
    let entries = scope
        .and_then(Value::as_object)
        .and_then(|scope| scope.get(&spec.event));
    if let Some(entries) = entries
        && !entries.is_array()
    {
        return Err(agent_file_error(format!(
            "{file} has a \"hooks.{}\" value that is not an array, so it was not changed.",
            spec.event
        )));
    }
    let target = Value::Object(spec.entry.clone());
    if let Some(Value::Array(entries)) = entries
        && entries.iter().any(|entry| json_deep_equal(entry, &target))
    {
        return Ok(text.to_string());
    }
    insert_hook(text, spec)
}

enum MergeResult {
    Settings(SettingsMerge),
    Hooks(HooksMerge),
    Document(DocumentMerge),
}

impl MergeResult {
    fn change(&self) -> &str {
        match self {
            Self::Settings(value) => &value.change,
            Self::Hooks(value) => &value.change,
            Self::Document(value) => &value.change,
        }
    }

    fn target(&self) -> &Map<String, Value> {
        match self {
            Self::Settings(value) => &value.settings,
            Self::Hooks(value) => &value.hooks,
            Self::Document(value) => &value.document,
        }
    }
}

type MergeFn = fn(&Value) -> PortResult<MergeResult>;

fn init_json_hook(
    options: &InitClaudeHooksOptions,
    file: &str,
    spec: &HookJson,
    merge: MergeFn,
    additional_hooks: &[HookJson],
) -> PortResult<InitAgentsResult> {
    hook_file_result(
        options,
        file,
        |before| {
            if before.is_none() && options.remove {
                return Ok(None);
            }
            let text = before.unwrap_or("{}\n").to_string();
            let parsed = parse_hooks_json(&text, file)?;
            let result = merge(&parsed)?;
            if options.remove {
                let mut remaining = text;
                for hook in additional_hooks.iter().rev() {
                    remaining = remove_hook(&remaining, hook)?;
                }
                return Ok(Some(remove_hook(&remaining, spec)?));
            }
            let post = if before.is_none() {
                format!(
                    "{}\n",
                    serde_json::to_string_pretty(&Value::Object(result.target().clone()))
                        .unwrap_or_default()
                )
            } else if result.change() == "unchanged" {
                text
            } else {
                insert_hook(&text, spec)?
            };
            if additional_hooks.is_empty() {
                return Ok(Some(post));
            }
            let mut updated = post;
            for hook in additional_hooks {
                updated = with_managed_hook(&updated, file, hook)?;
            }
            if before.is_none() {
                let parsed = parse_hooks_json(&updated, file)?;
                Ok(Some(format!(
                    "{}\n",
                    serde_json::to_string_pretty(&parsed).unwrap_or_default()
                )))
            } else {
                Ok(Some(updated))
            }
        },
        None,
    )
}

fn ensure_object<'a>(value: &'a Value, file: &str) -> PortResult<&'a Map<String, Value>> {
    value.as_object().ok_or_else(|| {
        agent_file_error(format!(
            "{file} does not hold a JSON object, so it was not changed."
        ))
    })
}

fn ensure_object_field<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    path: &str,
    file: &str,
) -> PortResult<Option<&'a Map<String, Value>>> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };
    value.as_object().map(Some).ok_or_else(|| {
        agent_file_error(format!(
            "{file} has a \"{path}\" value that is not an object, so it was not changed."
        ))
    })
}

fn ensure_array_field<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    path: &str,
    file: &str,
) -> PortResult<Option<&'a Vec<Value>>> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };
    value.as_array().map(Some).ok_or_else(|| {
        agent_file_error(format!(
            "{file} has a \"{path}\" value that is not an array, so it was not changed."
        ))
    })
}

/// Merges the post-edit entry into a parsed settings document, keeping every existing key and hook in place.
pub fn with_claude_code_post_tool_use(settings: &Value) -> PortResult<SettingsMerge> {
    let file = CLAUDE_CODE_SETTINGS_FILE;
    let object = ensure_object(settings, file)?;
    let mut hooks = ensure_object_field(object, "hooks", "hooks", file)?
        .cloned()
        .unwrap_or_default();
    let post = ensure_array_field(&hooks, "PostToolUse", "hooks.PostToolUse", file)?
        .cloned()
        .unwrap_or_default();
    if has_offing_grouped_hook(&post, "claude-code") {
        return Ok(SettingsMerge {
            settings: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_post = post;
    updated_post.push(Value::Object(grouped_entry(
        CLAUDE_CODE_HOOK_MATCHER,
        CLAUDE_CODE_HOOK_COMMAND,
        "timeout",
        60,
    )));
    hooks.insert("PostToolUse".into(), Value::Array(updated_post));
    let mut updated = object.clone();
    updated.insert("hooks".into(), Value::Object(hooks));
    Ok(SettingsMerge {
        settings: updated,
        change: "added".into(),
    })
}

pub fn init_claude_hooks(options: &InitClaudeHooksOptions) -> PortResult<InitClaudeHooksResult> {
    let additional = [
        claude_hook_spec("PreToolUse"),
        session_spec("claude-code", "start"),
        session_spec("claude-code", "end"),
    ];
    init_json_hook(
        options,
        CLAUDE_CODE_SETTINGS_FILE,
        &claude_hook_spec("PostToolUse"),
        |value| {
            Ok(MergeResult::Settings(with_claude_code_post_tool_use(
                value,
            )?))
        },
        &additional,
    )
}

/// Merges the post-edit entry into a parsed hooks document, keeping every existing key and hook in place.
pub fn with_codex_post_tool_use(hooks: &Value) -> PortResult<HooksMerge> {
    let file = CODEX_HOOKS_FILE;
    let object = ensure_object(hooks, file)?;
    let mut events = ensure_object_field(object, "hooks", "hooks", file)?
        .cloned()
        .unwrap_or_default();
    let post = ensure_array_field(&events, "PostToolUse", "hooks.PostToolUse", file)?
        .cloned()
        .unwrap_or_default();
    if has_offing_grouped_hook(&post, "codex") {
        return Ok(HooksMerge {
            hooks: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_post = post;
    updated_post.push(Value::Object(grouped_entry(
        CODEX_HOOK_MATCHER,
        CODEX_HOOK_COMMAND,
        "timeout",
        60,
    )));
    events.insert("PostToolUse".into(), Value::Array(updated_post));
    let mut updated = object.clone();
    updated.insert("hooks".into(), Value::Object(events));
    Ok(HooksMerge {
        hooks: updated,
        change: "added".into(),
    })
}

pub fn init_codex_hooks(options: &InitCodexHooksOptions) -> PortResult<InitCodexHooksResult> {
    let additional = [
        codex_hook_spec("PreToolUse"),
        session_spec("codex", "start"),
        session_spec("codex", "end"),
    ];
    init_json_hook(
        options,
        CODEX_HOOKS_FILE,
        &codex_hook_spec("PostToolUse"),
        |value| Ok(MergeResult::Hooks(with_codex_post_tool_use(value)?)),
        &additional,
    )
}

/// Merges the `afterFileEdit` entry into a parsed Cursor hooks document.
pub fn with_cursor_after_file_edit(document: &Value) -> PortResult<DocumentMerge> {
    let file = CURSOR_HOOKS_FILE;
    let object = ensure_object(document, file)?;
    let mut events = ensure_object_field(object, "hooks", "hooks", file)?
        .cloned()
        .unwrap_or_default();
    let after = ensure_array_field(&events, "afterFileEdit", "hooks.afterFileEdit", file)?
        .cloned()
        .unwrap_or_default();
    if has_offing_cursor_hook(&after) {
        return Ok(DocumentMerge {
            document: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_after = after;
    updated_after.push(Value::Object(object_value(vec![
        ("command", text(CURSOR_HOOK_COMMAND)),
        ("timeout", json!(60)),
    ])));
    events.insert("afterFileEdit".into(), Value::Array(updated_after));
    let mut updated = object.clone();
    let version = match object.get("version") {
        Some(Value::Number(number)) => Value::Number(number.clone()),
        _ => json!(1),
    };
    updated.insert("version".into(), version);
    updated.insert("hooks".into(), Value::Object(events));
    Ok(DocumentMerge {
        document: updated,
        change: "added".into(),
    })
}

/// Writes or merges the Cursor post-edit hook and keeps `.cursor/rules/offing.mdc`.
pub fn init_cursor_hooks(options: &InitCursorHooksOptions) -> PortResult<InitCursorHooksResult> {
    let spec = HookJson {
        event: "afterFileEdit".into(),
        wrapped: None,
        versioned: Some(true),
        entry: object_value(vec![
            ("command", text(CURSOR_HOOK_COMMAND)),
            ("timeout", json!(60)),
        ]),
    };
    let mut pre_entry = spec.entry.clone();
    pre_entry.insert("matcher".into(), text("Write|Edit|StrReplace"));
    let additional = [
        HookJson::new("preToolUse", pre_entry),
        session_spec("cursor", "start"),
        session_spec("cursor", "end"),
    ];
    let hooks = init_json_hook(
        options,
        CURSOR_HOOKS_FILE,
        &spec,
        |value| Ok(MergeResult::Document(with_cursor_after_file_edit(value)?)),
        &additional,
    )?;
    let rule = if options.remove {
        InitAgentsResult {
            file: CURSOR_RULES_FILE.into(),
            change: "unchanged".into(),
            written: false,
            diff: String::new(),
        }
    } else {
        update_agent_file(
            &js_resolve(&[&options.root]),
            CURSOR_RULES_FILE,
            &AgentFileOptions {
                dry_run: options.dry_run,
                create_prefix: Some(CURSOR_RULE_PREFIX.to_string()),
                update: None,
            },
        )?
    };
    Ok(InitCursorHooksResult { hooks, rule })
}

/// Merges the `AfterTool` entry into a parsed Gemini CLI settings document.
pub fn with_gemini_after_tool(settings: &Value) -> PortResult<SettingsMerge> {
    let file = GEMINI_SETTINGS_FILE;
    let object = ensure_object(settings, file)?;
    let mut hooks = ensure_object_field(object, "hooks", "hooks", file)?
        .cloned()
        .unwrap_or_default();
    let after = ensure_array_field(&hooks, "AfterTool", "hooks.AfterTool", file)?
        .cloned()
        .unwrap_or_default();
    if has_offing_grouped_hook(&after, "gemini") {
        return Ok(SettingsMerge {
            settings: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_after = after;
    updated_after.push(Value::Object(object_value(vec![
        ("matcher", text(GEMINI_HOOK_MATCHER)),
        (
            "hooks",
            Value::Array(vec![Value::Object(object_value(vec![
                ("name", text("offing")),
                ("type", text("command")),
                ("command", text(GEMINI_HOOK_COMMAND)),
                ("timeout", json!(GEMINI_HOOK_TIMEOUT_MS)),
            ]))]),
        ),
    ])));
    hooks.insert("AfterTool".into(), Value::Array(updated_after));
    let mut updated = object.clone();
    updated.insert("hooks".into(), Value::Object(hooks));
    Ok(SettingsMerge {
        settings: updated,
        change: "added".into(),
    })
}

pub fn init_gemini_hooks(options: &InitGeminiHooksOptions) -> PortResult<InitGeminiHooksResult> {
    let spec = HookJson::new(
        "AfterTool",
        object_value(vec![
            ("matcher", text(GEMINI_HOOK_MATCHER)),
            (
                "hooks",
                Value::Array(vec![Value::Object(object_value(vec![
                    ("name", text("offing")),
                    ("type", text("command")),
                    ("command", text(GEMINI_HOOK_COMMAND)),
                    ("timeout", json!(GEMINI_HOOK_TIMEOUT_MS)),
                ]))]),
            ),
        ]),
    );
    let additional = [
        session_spec("gemini", "start"),
        session_spec("gemini", "end"),
    ];
    init_json_hook(
        options,
        GEMINI_SETTINGS_FILE,
        &spec,
        |value| Ok(MergeResult::Settings(with_gemini_after_tool(value)?)),
        &additional,
    )
}

/// Merges the `postToolUse` entry into a parsed Copilot hooks document.
pub fn with_copilot_post_tool_use(document: &Value) -> PortResult<DocumentMerge> {
    let file = COPILOT_HOOKS_FILE;
    let object = ensure_object(document, file)?;
    if let Some(version) = object.get("version")
        && !matches!(version, Value::Number(number) if number.as_f64() == Some(1.0))
    {
        return Err(agent_file_error(format!(
            "{file} has a \"version\" value other than 1, so it was not changed."
        )));
    }
    let mut hooks = ensure_object_field(object, "hooks", "hooks", file)?
        .cloned()
        .unwrap_or_default();
    let post = ensure_array_field(&hooks, "postToolUse", "hooks.postToolUse", file)?
        .cloned()
        .unwrap_or_default();
    if post.iter().any(is_offing_copilot_entry) {
        return Ok(DocumentMerge {
            document: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_post = post;
    updated_post.push(Value::Object(object_value(vec![
        ("type", text("command")),
        ("matcher", text(COPILOT_HOOK_MATCHER)),
        ("command", text(COPILOT_HOOK_COMMAND)),
        ("timeoutSec", json!(COPILOT_HOOK_TIMEOUT_SEC)),
    ])));
    hooks.insert("postToolUse".into(), Value::Array(updated_post));
    let mut updated = object.clone();
    let version = match object.get("version") {
        Some(Value::Number(number)) => Value::Number(number.clone()),
        _ => json!(1),
    };
    updated.insert("version".into(), version);
    updated.insert("hooks".into(), Value::Object(hooks));
    Ok(DocumentMerge {
        document: updated,
        change: "added".into(),
    })
}

pub fn init_copilot_hooks(options: &InitCopilotHooksOptions) -> PortResult<InitCopilotHooksResult> {
    let spec = HookJson {
        event: "postToolUse".into(),
        wrapped: None,
        versioned: Some(true),
        entry: object_value(vec![
            ("type", text("command")),
            ("matcher", text(COPILOT_HOOK_MATCHER)),
            ("command", text(COPILOT_HOOK_COMMAND)),
            ("timeoutSec", json!(COPILOT_HOOK_TIMEOUT_SEC)),
        ]),
    };
    let additional = [
        session_spec("copilot", "start"),
        session_spec("copilot", "end"),
    ];
    init_json_hook(
        options,
        COPILOT_HOOKS_FILE,
        &spec,
        |value| Ok(MergeResult::Document(with_copilot_post_tool_use(value)?)),
        &additional,
    )
}

/// Writes Cline's project-level `PostToolUse` file hook.
pub fn init_cline_hooks(options: &InitClineHooksOptions) -> PortResult<InitClineHooksResult> {
    hook_file_result(
        options,
        CLINE_HOOKS_FILE,
        |before| {
            if options.remove {
                return Ok(if before == Some(CLINE_HOOK_SCRIPT) {
                    Some(NO_OP_SCRIPT.to_string())
                } else {
                    before.map(str::to_string)
                });
            }
            if let Some(before) = before
                && before != NO_OP_SCRIPT
                && before != CLINE_HOOK_SCRIPT
            {
                return Err(agent_file_error(format!(
                    "{CLINE_HOOKS_FILE} already holds a hook Offing did not write, so it was not changed. Add \"{CLINE_HOOK_COMMAND}\" to it yourself."
                )));
            }
            Ok(Some(CLINE_HOOK_SCRIPT.to_string()))
        },
        Some(0o755),
    )
}

/// Cline has one executable per event. Leave existing user scripts intact.
pub fn init_cline_session_start(
    options: &InitClineHooksOptions,
) -> PortResult<InitClineHooksResult> {
    let script = format!("{NO_OP_SCRIPT}exec offing hook session-start cline\n");
    hook_file_result(
        options,
        CLINE_SESSION_FILE,
        |before| {
            if options.remove {
                return Ok(if before == Some(script.as_str()) {
                    Some(NO_OP_SCRIPT.to_string())
                } else {
                    before.map(str::to_string)
                });
            }
            if before.is_none() || before == Some(NO_OP_SCRIPT) {
                Ok(Some(script.clone()))
            } else {
                Ok(None)
            }
        },
        Some(0o755),
    )
}

/// Merges the `PostToolUse` entry into a parsed Devin hooks document.
pub fn with_devin_post_tool_use(document: &Value) -> PortResult<DocumentMerge> {
    let file = DEVIN_HOOKS_FILE;
    let object = ensure_object(document, file)?;
    let post = ensure_array_field(object, "PostToolUse", "PostToolUse", file)?
        .cloned()
        .unwrap_or_default();
    if has_offing_grouped_hook(&post, "devin") {
        return Ok(DocumentMerge {
            document: object.clone(),
            change: "unchanged".into(),
        });
    }
    let mut updated_post = post;
    updated_post.push(Value::Object(grouped_entry(
        DEVIN_HOOK_MATCHER,
        DEVIN_HOOK_COMMAND,
        "timeout",
        DEVIN_HOOK_TIMEOUT_SEC,
    )));
    let mut updated = object.clone();
    updated.insert("PostToolUse".into(), Value::Array(updated_post));
    Ok(DocumentMerge {
        document: updated,
        change: "added".into(),
    })
}

pub fn init_devin_hooks(options: &InitDevinHooksOptions) -> PortResult<InitDevinHooksResult> {
    let mut spec = HookJson::new(
        "PostToolUse",
        grouped_entry(
            DEVIN_HOOK_MATCHER,
            DEVIN_HOOK_COMMAND,
            "timeout",
            DEVIN_HOOK_TIMEOUT_SEC,
        ),
    );
    spec.wrapped = Some(false);
    let additional = [session_spec("devin", "start"), session_spec("devin", "end")];
    init_json_hook(
        options,
        DEVIN_HOOKS_FILE,
        &spec,
        |value| Ok(MergeResult::Document(with_devin_post_tool_use(value)?)),
        &additional,
    )
}

/// The instruction file `init --agents` writes: the one asked for, else the one present, else AGENTS.md.
pub fn agent_file_name(root: &str, asked: Option<&str>) -> PortResult<String> {
    if let Some(asked) = asked.filter(|name| !name.is_empty()) {
        return Ok(asked.to_string());
    }
    if read(&js_join(&[root, "AGENTS.md"]))?.is_some() {
        return Ok("AGENTS.md".into());
    }
    if read(&js_join(&[root, "CLAUDE.md"]))?.is_none() {
        return Ok("AGENTS.md".into());
    }
    Ok("CLAUDE.md".into())
}

pub fn init_agents(options: &InitAgentsOptions) -> PortResult<InitAgentsResult> {
    let root = js_resolve(&[&options.root]);
    let info = std::fs::symlink_metadata(&root).ok();
    if !info.is_some_and(|info| info.file_type().is_dir()) {
        let message = i18n::t("{path} is not a directory.", Some(&json!({ "path": root })));
        return Err(agent_file_error(message));
    }
    let file = agent_file_name(&root, options.file.as_deref())?;
    update_agent_file(
        &root,
        &file,
        &AgentFileOptions {
            dry_run: options.dry_run,
            create_prefix: None,
            update: None,
        },
    )
}

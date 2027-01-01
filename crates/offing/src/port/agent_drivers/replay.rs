//! Port of `src/agent-drivers/replay.ts`.

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Component, Path};
use std::sync::Arc;

use flate2::read::GzDecoder;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::port::agent_drivers::contract::{AgentDriver, make_result};
use crate::port::agent_drivers::result::{number_or_null, read_json_file, record, valid_paths};
use crate::port::autopilot::limits::budget::{
    ActiveAdmission, Admission, Budget, BudgetUsage, create_budget, performance_now,
};
use crate::port::autopilot::limits::scope::{PathScope, create_path_scope};
use crate::port::autopilot::limits::secrets::{ChildEnvironments, child_environments};
use crate::port::offing_error::{
    js_join, js_json_parse, js_lossy_text, js_number_value, node_fs_error,
};
use crate::port::required::{CoreResult, JsError};

const FREE_TURN: BudgetUsage = BudgetUsage {
    turns: 1.0,
    tokens: 0.0,
    cost_cents: 0.0,
};

#[cfg(all(
    unix,
    any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
const O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
const O_NONBLOCK: i32 = 0x0004;
#[cfg(all(unix, any(target_os = "linux", target_os = "android")))]
const O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(unix, any(target_os = "linux", target_os = "android")))]
const O_NONBLOCK: i32 = 0o4000;

fn port_error(error: crate::port::offing_error::PortError) -> JsError {
    let converted = JsError::new(&error.name, error.message);
    match error.code {
        Some(code) => converted.with_code(code),
        None => converted,
    }
}

fn refusal(reason: &str, message: impl Into<String>) -> JsError {
    JsError::new("ReplayRefusal", message).with_code(reason)
}

fn is_refusal(error: &JsError) -> bool {
    error.name == "ReplayRefusal"
}

pub fn reject_budget(stop: &str) -> JsError {
    refusal(stop, format!("Autopilot budget stopped the run at {stop}."))
}

// ---------------------------------------------------------------------------
// Path and file helpers
// ---------------------------------------------------------------------------

fn is_path_separator(character: char) -> bool {
    character == '/' || (cfg!(windows) && character == '\\')
}

fn js_dirname(path: &str) -> String {
    if path.is_empty() {
        return ".".into();
    }
    let bytes = path.as_bytes();
    let root_length = if cfg!(windows) {
        if path.starts_with("\\\\") || path.starts_with("//") {
            let mut components = 0;
            let mut end = 0;
            for (index, character) in path.char_indices() {
                if matches!(character, '/' | '\\') && index > end {
                    components += 1;
                    if components == 2 {
                        end = index + character.len_utf8();
                        break;
                    }
                }
            }
            end
        } else if path.len() >= 2 && bytes[1] == b':' {
            if path.len() >= 3 && (bytes[2] == b'/' || bytes[2] == b'\\') {
                3
            } else {
                2
            }
        } else if path.starts_with('/') || path.starts_with('\\') {
            1
        } else {
            0
        }
    } else if path.starts_with('/') {
        1
    } else {
        0
    };
    let mut end = path.len();
    while end > root_length
        && path[..end]
            .chars()
            .next_back()
            .is_some_and(is_path_separator)
    {
        end -= 1;
    }
    let trimmed = &path[..end];
    let mut split = None;
    for (index, character) in trimmed.char_indices() {
        if is_path_separator(character) {
            split = Some(index);
        }
    }
    match split {
        None if root_length > 0 && trimmed.len() == root_length => trimmed.to_owned(),
        None if root_length > 1
            && path[..root_length]
                .chars()
                .next_back()
                .is_some_and(is_path_separator) =>
        {
            path[..root_length].to_owned()
        }
        None => ".".into(),
        Some(index) if index < root_length => path[..root_length].to_owned(),
        Some(0) => "/".into(),
        Some(index) => {
            let mut dir_end = index;
            while dir_end > root_length
                && path[..dir_end]
                    .chars()
                    .next_back()
                    .is_some_and(is_path_separator)
            {
                dir_end -= 1;
            }
            if dir_end == 0 {
                "/".into()
            } else if dir_end < root_length {
                path[..root_length].to_owned()
            } else {
                path[..dir_end].to_owned()
            }
        }
    }
}

fn strip_windows_verbatim(path: String) -> String {
    #[cfg(windows)]
    {
        if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = path.strip_prefix(r"\\?\") {
            return rest.to_owned();
        }
    }
    path
}

fn relative_path(from: &str, to: &str) -> String {
    let from_components: Vec<Component<'_>> = Path::new(from)
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect();
    let to_components: Vec<Component<'_>> = Path::new(to)
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect();
    let mut common = 0usize;
    while common < from_components.len()
        && common < to_components.len()
        && from_components[common] == to_components[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_components.len() {
        parts.push("..".into());
    }
    for component in &to_components[common..] {
        parts.push(component.as_os_str().to_string_lossy().into_owned());
    }
    parts.join(std::path::MAIN_SEPARATOR_STR)
}

fn realpath(path: &str) -> CoreResult<String> {
    std::fs::canonicalize(path)
        .map(|resolved| strip_windows_verbatim(resolved.to_string_lossy().into_owned()))
        .map_err(|error| port_error(node_fs_error(&error, "realpath", path)))
}

/// ```typescript
/// inside(root: string, path: string): Promise<boolean>
/// ```
pub fn inside(root: &str, path: &str) -> CoreResult<bool> {
    let joined = js_join(&[root, path]);
    let father = js_dirname(&joined);
    let real_father = realpath(&father)?;
    let real_relative = relative_path(root, &real_father);
    let lexical_relative = relative_path(root, &father);
    #[cfg(windows)]
    {
        Ok(real_relative.eq_ignore_ascii_case(&lexical_relative))
    }
    #[cfg(not(windows))]
    {
        Ok(real_relative == lexical_relative)
    }
}

/// ```typescript
/// destinationMode(path: string): Promise<number | undefined>
/// ```
pub fn destination_mode(path: &str) -> CoreResult<Option<u32>> {
    match std::fs::symlink_metadata(path) {
        Ok(info) => {
            if !info.is_file() {
                return Err(JsError::error("Replay target must be a regular file."));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                Ok(Some(info.mode() & 0o777))
            }
            #[cfg(not(unix))]
            {
                Ok(Some(0o666))
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(port_error(node_fs_error(&error, "lstat", path))),
    }
}

fn temporary_directory(parent: &str, prefix: &str) -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    loop {
        let count = COUNTER.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let seed = (nanos as u64)
            .wrapping_add((std::process::id() as u64) << 32)
            .wrapping_add(count);
        let mut suffix = String::with_capacity(6);
        let mut value = seed;
        for _ in 0..6 {
            suffix.push(alphabet[(value % alphabet.len() as u64) as usize] as char);
            value = value / alphabet.len() as u64 + 7;
        }
        let path = js_join(&[parent, &format!("{prefix}{suffix}")]);
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(port_error(node_fs_error(&error, "mkdtemp", &path))),
        }
    }
}

fn write_bytes(path: &str, content: &[u8]) -> CoreResult<()> {
    let mode = destination_mode(path)?;
    let parent = js_dirname(path);
    let temporary = temporary_directory(&parent, ".offing-replay-")?;
    let file = js_join(&[&temporary, "content"]);
    let result = (|| -> CoreResult<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            if let Some(mode) = mode {
                options.mode(mode);
            }
        }
        let mut handle = options
            .open(&file)
            .map_err(|error| port_error(node_fs_error(&error, "open", &file)))?;
        std::io::Write::write_all(&mut handle, content)
            .map_err(|error| port_error(node_fs_error(&error, "write", &file)))?;
        drop(handle);
        std::fs::rename(&file, path)
            .map_err(|error| port_error(node_fs_error(&error, "rename", path)))
    })();
    let _ = std::fs::remove_dir_all(&temporary);
    result
}

/// ```typescript
/// write(path: string, content: string | Uint8Array): Promise<void>
/// ```
pub fn write(path: &str, content: &str) -> CoreResult<()> {
    write_bytes(path, js_lossy_text(content).as_bytes())
}

// ---------------------------------------------------------------------------
// Snapshot parsing
// ---------------------------------------------------------------------------

fn parse_usage(value: &Value) -> Option<BudgetUsage> {
    let usage = record(value)?;
    let turns = number_or_null(usage.get("turns").unwrap_or(&Value::Null), true)?;
    let tokens = number_or_null(usage.get("tokens").unwrap_or(&Value::Null), true)?;
    let cost_cents = number_or_null(usage.get("costCents").unwrap_or(&Value::Null), true)?;
    if turns == 0.0 {
        return None;
    }
    Some(BudgetUsage {
        turns,
        tokens,
        cost_cents,
    })
}

/// ```typescript
/// edits(value: unknown): Array<[string, string]>
/// ```
pub fn edits(value: &Value) -> CoreResult<Vec<(String, String)>> {
    let Some(turn) = record(value) else {
        return Err(JsError::error("Invalid replay turn."));
    };
    let entries: Vec<(&String, &Value)> = turn.iter().collect();
    let paths = Value::Array(
        entries
            .iter()
            .map(|(path, _)| Value::String((*path).clone()))
            .collect(),
    );
    if !valid_paths(&paths) {
        return Err(JsError::error("Invalid replay file path."));
    }
    let mut output = Vec::with_capacity(entries.len());
    for (path, content) in entries {
        let Some(content) = content.as_str() else {
            return Err(JsError::error("Replay file content must be text."));
        };
        output.push((path.clone(), content.to_owned()));
    }
    Ok(output)
}

/// ```typescript
/// recordedUsage(value: unknown, count: number): BudgetUsage[]
/// ```
pub fn recorded_usage(value: Option<&Value>, count: usize) -> CoreResult<Vec<BudgetUsage>> {
    let Some(value) = value else {
        return Ok(vec![FREE_TURN; count]);
    };
    let Some(items) = value.as_array() else {
        return Err(JsError::error("Invalid replay turn usage."));
    };
    if items.len() != count {
        return Err(JsError::error("Invalid replay turn usage."));
    }
    let mut output = Vec::with_capacity(count);
    for item in items {
        let Some(usage) = parse_usage(item) else {
            return Err(JsError::error("Invalid replay turn usage."));
        };
        output.push(usage);
    }
    Ok(output)
}

fn replay_budget(
    config: &Value,
    now: Option<Arc<NowFn>>,
    started: Option<f64>,
    used: Option<BudgetUsage>,
) -> Budget {
    let now = now.unwrap_or_else(|| Arc::new(performance_now));
    let budget = config.get("budget").cloned().unwrap_or(Value::Null);
    create_budget(&budget, move || now(), started, used)
}

// ---------------------------------------------------------------------------
// Guardrails
// ---------------------------------------------------------------------------

pub type PermitPredicate = dyn Fn(&str) -> bool + Send + Sync;
pub type BeforeTurn = dyn Fn(usize) -> CoreResult<Box<PermitPredicate>> + Send + Sync;
pub type AfterTurn = dyn Fn(usize, &[String], BudgetUsage) -> CoreResult<bool> + Send + Sync;
pub type NowFn = dyn Fn() -> f64 + Send + Sync;

#[derive(Clone, Default)]
pub struct ReplayGuardrails {
    pub config: Value,
    pub packets: Vec<Value>,
    pub test_files: Vec<String>,
    pub environment: Option<Value>,
    pub now: Option<Arc<NowFn>>,
    pub started: Option<f64>,
    pub used: Option<BudgetUsage>,
    pub before_turn: Option<Arc<BeforeTurn>>,
    pub after_turn: Option<Arc<AfterTurn>>,
}

pub struct ReplayGuard {
    pub scope: PathScope,
    pub budget: Budget,
    pub environments: ChildEnvironments,
}

impl ReplayGuard {
    pub fn permits(&self, path: &str) -> bool {
        self.scope.permits(path)
    }

    pub fn contains_secret(&self, text: &str) -> bool {
        self.environments.contains_secret(text)
    }

    pub fn redact(&self, text: &str) -> String {
        self.environments.redact(text)
    }
}

fn process_environment() -> Value {
    Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    )
}

/// ```typescript
/// guardrails(options: ReplayGuardrails)
/// ```
pub fn guardrails(options: &ReplayGuardrails) -> ReplayGuard {
    let environment = options
        .environment
        .clone()
        .filter(|value| !value.is_null())
        .unwrap_or_else(process_environment);
    let secret_env: Vec<String> = options
        .config
        .get("secretEnv")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let environments = child_environments(&environment, "replay", &secret_env);
    let scope = create_path_scope(&options.config, &options.packets, &options.test_files);
    let budget = replay_budget(
        &options.config,
        options.now.clone(),
        options.started,
        options.used.clone(),
    );
    ReplayGuard {
        scope,
        budget,
        environments,
    }
}

// ---------------------------------------------------------------------------
// Replay snapshot planning and guarded application
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedTurn {
    pub turn: Vec<(String, String)>,
    pub usage: BudgetUsage,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedData {
    pub root: String,
    pub turns: Vec<PlannedTurn>,
}

fn sort_js_strings(values: &mut [String]) {
    values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
}

/// ```typescript
/// plan(file: string, input: AgentRunInput, guard?: ReturnType<typeof guardrails>)
/// ```
pub fn plan(file: &str, input: &Value, guard: Option<&ReplayGuard>) -> CoreResult<PlannedData> {
    let parsed = read_json_file(file, 8.0 * 1024.0 * 1024.0).map_err(port_error)?;
    let snapshot = record(&parsed)
        .filter(|snapshot| {
            snapshot.get("schemaVersion").and_then(Value::as_str) == Some("offing.agent-replay.v1")
                && snapshot.get("turns").is_some_and(Value::is_array)
        })
        .ok_or_else(|| JsError::error("Expected offing.agent-replay.v1 turns."))?;
    let worktree = input
        .get("worktreePath")
        .and_then(Value::as_str)
        .unwrap_or("");
    let root = realpath(worktree)?;
    let raw_turns = snapshot
        .get("turns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut turns = Vec::with_capacity(raw_turns.len());
    for turn in &raw_turns {
        turns.push(edits(turn)?);
    }
    let usage = recorded_usage(snapshot.get("turnUsage"), turns.len())?;
    let mut paths: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for turn in &turns {
        for (path, _) in turn {
            if seen.insert(path.clone()) {
                paths.push(path.clone());
            }
        }
    }
    sort_js_strings(&mut paths);
    let allowed: Option<HashSet<String>> = match input.get("allowedPaths") {
        Some(value) if crate::port::offing_error::js_truthy(value) => match value {
            Value::Array(values) => Some(
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            ),
            _ => Some(HashSet::new()),
        },
        _ => None,
    };
    if let Some(guard) = guard
        && turns.iter().any(|turn| {
            turn.iter().any(|(path, content)| {
                guard.contains_secret(path) || guard.contains_secret(content)
            })
        })
    {
        return Err(refusal(
            "secret-turn-diff",
            "Autopilot refused a secret in a replay turn.",
        ));
    }
    for path in &paths {
        let in_scope = match guard {
            Some(guard) => {
                guard.scope.permits(path) && allowed.as_ref().is_none_or(|set| set.contains(path))
            }
            None => allowed.as_ref().is_some_and(|set| set.contains(path)),
        };
        if !in_scope || !inside(&root, path)? {
            return Err(refusal(
                "outside-path-scope",
                format!("Replay attempted a write outside its scope: {path}"),
            ));
        }
        destination_mode(&js_join(&[&root, path]))?;
    }
    let planned = turns
        .into_iter()
        .enumerate()
        .map(|(index, turn)| PlannedTurn {
            turn,
            usage: usage.get(index).cloned().unwrap_or(FREE_TURN),
        })
        .collect();
    Ok(PlannedData {
        root,
        turns: planned,
    })
}

pub trait Meter {
    fn check(&self) -> Option<String>;
    fn finish(&self) -> Option<String>;
}

/// ```typescript
/// applyGuarded(root: string, turn: Array<[string, string]>, meter: { check: () => string | null; finish: () => string | null }): Promise<string | null>
/// ```
pub fn apply_guarded(
    root: &str,
    turn: &[(String, String)],
    meter: &dyn Meter,
) -> CoreResult<Option<String>> {
    let mut originals: HashMap<String, Option<Vec<u8>>> = HashMap::new();
    for (path, _) in turn {
        if let Some(stop) = meter.check() {
            return Ok(Some(stop));
        }
        let file = js_join(&[root, path]);
        let mode = destination_mode(&file)?;
        let original = match mode {
            None => None,
            Some(_) => Some(
                std::fs::read(&file)
                    .map_err(|error| port_error(node_fs_error(&error, "open", &file)))?,
            ),
        };
        originals.insert(file, original);
    }
    let mut changed: Vec<String> = Vec::new();
    let mut accepted = false;
    let mut outcome: CoreResult<Option<String>> = Ok(None);
    for (path, content) in turn {
        if let Some(stop) = meter.check() {
            outcome = Ok(Some(stop));
            break;
        }
        let file = js_join(&[root, path]);
        match write(file.as_str(), content) {
            Ok(()) => changed.push(file),
            Err(error) => {
                outcome = Err(error);
                break;
            }
        }
    }
    if matches!(&outcome, Ok(None)) {
        let stop = meter.finish();
        accepted = stop.is_none();
        outcome = Ok(stop);
    }
    if !accepted {
        for file in changed.iter().rev() {
            let original = originals.get(file).and_then(|value| value.as_ref());
            match original {
                Some(bytes) => {
                    write_bytes(file, bytes)?;
                }
                None => {
                    if let Err(error) = std::fs::remove_file(file) {
                        return Err(port_error(node_fs_error(&error, "rm", file)));
                    }
                }
            }
        }
    }
    outcome
}

struct PermitMeter<'a> {
    permit: &'a ActiveAdmission,
    usage: BudgetUsage,
}

impl Meter for PermitMeter<'_> {
    fn check(&self) -> Option<String> {
        self.permit.check(&self.usage)
    }

    fn finish(&self) -> Option<String> {
        self.permit.finish(&self.usage)
    }
}

/// ```typescript
/// applyReplayTurn(root: string, turn: Array<[string, string]>, usage: BudgetUsage, guard: ReturnType<typeof guardrails> | undefined, confirm?: (wallTimeMs: number) => Promise<void>): Promise<void>
/// ```
pub fn apply_replay_turn(
    root: &str,
    turn: &[(String, String)],
    usage: BudgetUsage,
    guard: Option<&ReplayGuard>,
    confirm: Option<&dyn Fn(f64) -> CoreResult<()>>,
) -> CoreResult<()> {
    let Some(guard) = guard else {
        for (path, content) in turn {
            write(&js_join(&[root, path]), content)?;
        }
        return Ok(());
    };
    let permit = match guard.budget.begin() {
        Admission::Stop(stop) => return Err(reject_budget(&stop)),
        Admission::Active(permit) => permit,
    };
    if let Some(stop) = permit.check(&usage) {
        return Err(reject_budget(&stop));
    }
    if let Some(confirm) = confirm {
        confirm(permit.limits().wall_time_ms)?;
    }
    let meter = PermitMeter {
        permit: &permit,
        usage,
    };
    if let Some(stop) = apply_guarded(root, turn, &meter)? {
        return Err(reject_budget(&stop));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Container boundary
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerResult {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub trait DockerSession: Send + Sync {
    fn prepare_image(&self, timeout_ms: f64) -> CoreResult<String>;
    fn archive_tree(&self, staging: &str) -> CoreResult<Vec<u8>>;
    fn sandbox(
        &self,
        image: &str,
        source: &[u8],
        eval: &str,
        timeout_ms: f64,
    ) -> CoreResult<WorkerResult>;
}

/// The deferred `src/test-runners/docker.ts` boundary.
pub trait DockerRuntime: Send + Sync {
    fn connect(&self, folder: &str) -> CoreResult<Box<dyn DockerSession>>;
}

pub struct DeferredDockerRuntime;

impl DockerRuntime for DeferredDockerRuntime {
    fn connect(&self, _folder: &str) -> CoreResult<Box<dyn DockerSession>> {
        Err(JsError::error(
            "deferred: src/test-runners/docker.ts connectDocker is not wired yet",
        ))
    }
}

#[derive(Clone, Default)]
pub struct ContainerOptions {
    pub connect: Option<Arc<dyn DockerRuntime>>,
}

fn replay_worker_script() -> String {
    [
        r#"  import { createHash as hashEditedFile } from "node:crypto";"#,
        r#"  import { readFile as readWorkerFile } from "node:fs/promises";"#,
        r#"  import { createReplayDriver } from "./agent-drivers/replay.js";"#,
        r#"  const config = JSON.parse(await readWorkerFile("./config.json", "utf8"));"#,
        r#"  const output = await createReplayDriver("./recording.json", { config, packets: [], testFiles: [] }).run({"#,
        r#"    worktreePath: "./checkout", prompt: "", timeoutMs: config.budget.run.wallTimeMs,"#,
        r#"  });"#,
        r#"  const files = [];"#,
        r#"  for (const path of output.result.filesTouched) {"#,
        r#"    const contents = await readWorkerFile("./checkout/" + path);"#,
        r#"    files.push([path, hashEditedFile("sha256").update(contents).digest("hex")]);"#,
        r#"  }"#,
        r#"  process.stdout.write(JSON.stringify({ completed: output.result.turns, stopped: output.stopReason ?? null, files }));"#,
    ]
    .join("\n")
}

fn read_receipt(bytes: &[u8], turns: &[PlannedTurn]) -> CoreResult<ReplayReceipt> {
    let text = String::from_utf8_lossy(bytes);
    let parsed = js_json_parse(&text).map_err(port_error)?;
    let Some(raw) = record(&parsed) else {
        return Err(JsError::error("Invalid replay container receipt."));
    };
    let completed = raw
        .get("completed")
        .and_then(|value| number_or_null(value, true));
    let stopped = raw.get("stopped");
    let Some(completed) = completed else {
        return Err(JsError::error("Invalid replay container receipt."));
    };
    if completed > turns.len() as f64
        || (matches!(stopped, Some(Value::Null)) && completed != turns.len() as f64)
    {
        return Err(JsError::error("Invalid replay container receipt."));
    }
    let stopped_text = if matches!(stopped, Some(Value::Null)) {
        None
    } else {
        let Some(text) = stopped.and_then(Value::as_str) else {
            return Err(JsError::error("Invalid replay container stop reason."));
        };
        let valid = regex::Regex::new(r"^(?:run|turn)\.(?:wallTimeMs|turns|tokens|costCents)$")
            .map(|pattern| pattern.is_match(text))
            .unwrap_or(false);
        if !valid {
            return Err(JsError::error("Invalid replay container stop reason."));
        }
        Some(text.to_owned())
    };
    let completed_count = completed as usize;
    let mut files: HashMap<String, String> = HashMap::new();
    for planned in turns.iter().take(completed_count) {
        for (path, text) in &planned.turn {
            let safe = js_lossy_text(text);
            files.insert(
                path.clone(),
                format!("{:x}", Sha256::digest(safe.as_bytes())),
            );
        }
    }
    let mut entries: Vec<(String, String)> = files.into_iter().collect();
    entries.sort_by(|(left, _), (right, _)| left.encode_utf16().cmp(right.encode_utf16()));
    let expected = Value::Array(
        entries
            .into_iter()
            .map(|(path, hash)| Value::Array(vec![Value::String(path), Value::String(hash)]))
            .collect(),
    );
    let expected_text = serde_json::to_string(&expected).unwrap_or_default();
    let actual_text = raw
        .get("files")
        .and_then(|value| serde_json::to_string(value).ok());
    if actual_text.as_deref() != Some(expected_text.as_str()) {
        return Err(JsError::error("Replay container file hashes do not match."));
    }
    Ok(ReplayReceipt {
        completed: completed_count,
        stopped: stopped_text,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayReceipt {
    pub completed: usize,
    pub stopped: Option<String>,
}

/// ```typescript
/// replayInContainer(turns: readonly PlannedTurn[], options: ReplayGuardrails, connect?: ConnectDocker, turnWallTimeMs?: number): Promise<ReplayReceipt>
/// ```
pub fn replay_in_container(
    turns: &[PlannedTurn],
    options: &ReplayGuardrails,
    connect: Option<&dyn DockerRuntime>,
    turn_wall_time_ms: Option<f64>,
) -> CoreResult<ReplayReceipt> {
    let now = performance_now();
    let run_wall_time = options
        .config
        .get("budget")
        .and_then(|budget| budget.get("run"))
        .and_then(|run| run.get("wallTimeMs"))
        .and_then(Value::as_f64)
        .unwrap_or(300_000.0);
    let run_deadline = options.started.unwrap_or(now) + run_wall_time;
    let turn_deadline = now + turn_wall_time_ms.unwrap_or(f64::INFINITY);
    let deadline = run_deadline.min(turn_deadline);
    let reason = if deadline == run_deadline {
        "run.wallTimeMs"
    } else {
        "turn.wallTimeMs"
    };
    let remaining = || (deadline - performance_now()).floor();
    let folder = temporary_directory(
        &std::env::temp_dir().to_string_lossy(),
        "offing-replay-container-",
    )?;
    let result = (|| -> CoreResult<ReplayReceipt> {
        let staging = js_join(&[&folder, "source"]);
        std::fs::create_dir(&staging)
            .map_err(|error| port_error(node_fs_error(&error, "mkdir", &staging)))?;
        let deferred;
        let runtime: &dyn DockerRuntime = match connect {
            Some(runtime) => runtime,
            None => {
                deferred = DeferredDockerRuntime;
                &deferred
            }
        };
        let docker = runtime.connect(&folder)?;
        let budget = remaining();
        if budget < 1.0 {
            return Err(reject_budget(reason));
        }
        let timeout = budget.min(120_000.0);
        let image = docker.prepare_image(timeout)?;
        let initial = remaining();
        if initial < 1.0 {
            return Err(reject_budget(reason));
        }
        stage_worker(&staging, turns, &options.config, initial)?;
        let source = docker.archive_tree(&staging)?;
        if remaining() < 1.0 {
            return Err(reject_budget(reason));
        }
        let worker = docker.sandbox(&image, &source, &replay_worker_script(), timeout)?;
        if worker.exit_code != 0 {
            return Err(JsError::error("The trusted replay worker failed."));
        }
        let _ = &worker.stderr;
        read_receipt(&worker.stdout, turns)
    })();
    let _ = std::fs::remove_dir_all(&folder);
    match result {
        Ok(receipt) => Ok(receipt),
        Err(error) => {
            if is_refusal(&error) {
                return Err(error);
            }
            if remaining() < 1.0 {
                return Err(reject_budget(reason));
            }
            Err(refusal(
                "container-runtime-unavailable",
                "The pinned replay container is unavailable.",
            ))
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptedTurns {
    pub turns: Vec<PlannedTurn>,
    pub stopped: Option<String>,
}

/// ```typescript
/// acceptedTurns(turns: PlannedTurn[], options?: ReplayGuardrails, connect?: ConnectDocker)
/// ```
pub fn accepted_turns(
    turns: &[PlannedTurn],
    options: Option<&ReplayGuardrails>,
    connect: Option<&dyn DockerRuntime>,
) -> CoreResult<AcceptedTurns> {
    let Some(options) = options else {
        return Ok(AcceptedTurns {
            turns: turns.to_vec(),
            stopped: None,
        });
    };
    if let Some(first) = turns.first() {
        let budget = replay_budget(&options.config, options.now.clone(), options.started, None);
        let permit = match budget.begin() {
            Admission::Stop(stop) => return Err(reject_budget(&stop)),
            Admission::Active(permit) => permit,
        };
        if let Some(stop) = permit.check(&first.usage) {
            return Err(reject_budget(&stop));
        }
    }
    let receipt = replay_in_container(turns, options, connect, None)?;
    Ok(AcceptedTurns {
        turns: turns.iter().take(receipt.completed).cloned().collect(),
        stopped: receipt.stopped,
    })
}

/// ```typescript
/// confirmContainerTurn(turn: PlannedTurn, options: ReplayGuardrails, connect: ConnectDocker | undefined, wallTimeMs: number): Promise<void>
/// ```
pub fn confirm_container_turn(
    turn: &PlannedTurn,
    options: &ReplayGuardrails,
    connect: Option<&dyn DockerRuntime>,
    wall_time_ms: f64,
) -> CoreResult<()> {
    let receipt = replay_in_container(
        std::slice::from_ref(turn),
        options,
        connect,
        Some(wall_time_ms),
    )?;
    if let Some(stop) = receipt.stopped {
        return Err(reject_budget(&stop));
    }
    Ok(())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReplayProgress {
    pub applied: HashSet<String>,
    pub completed: usize,
}

/// ```typescript
/// replayTurns(data, options, guard, progress, container): Promise<void>
/// ```
pub fn replay_turns(
    data: &PlannedData,
    options: Option<&ReplayGuardrails>,
    guard: Option<&ReplayGuard>,
    progress: &mut ReplayProgress,
    container: Option<&ContainerOptions>,
) -> CoreResult<()> {
    let incremental = options
        .is_some_and(|options| options.before_turn.is_some() || options.after_turn.is_some());
    let batched_options = if container.is_some() && !incremental {
        options
    } else {
        None
    };
    let connect = container.and_then(|container| container.connect.as_deref());
    let accepted = accepted_turns(&data.turns, batched_options, connect)?;
    let stopped = accepted.stopped;
    for planned in &accepted.turns {
        let number = progress.completed + 1;
        let permits = match options.and_then(|options| options.before_turn.as_ref()) {
            Some(hook) => Some(hook(number)?),
            None => None,
        };
        let files: Vec<String> = planned.turn.iter().map(|(path, _)| path.clone()).collect();
        if let Some(permits) = permits.as_deref()
            && !files.iter().all(|path| permits(path))
        {
            return Err(refusal(
                "outside-path-scope",
                "Replay left the current packet scope.",
            ));
        }
        if incremental
            && let Some(options) = options
            && container.is_some()
        {
            let confirm =
                |wall_time_ms: f64| confirm_container_turn(planned, options, connect, wall_time_ms);
            apply_replay_turn(
                &data.root,
                &planned.turn,
                planned.usage.clone(),
                guard,
                Some(&confirm),
            )?;
        } else {
            apply_replay_turn(
                &data.root,
                &planned.turn,
                planned.usage.clone(),
                guard,
                None,
            )?;
        }
        for path in &files {
            progress.applied.insert(path.clone());
        }
        progress.completed = number;
        if let Some(after) = options.and_then(|options| options.after_turn.as_ref())
            && after(number, &files, planned.usage.clone())?
        {
            break;
        }
    }
    if let Some(stop) = stopped {
        return Err(reject_budget(&stop));
    }
    Ok(())
}

pub type LocalBeforeTurn = dyn Fn(usize) -> CoreResult<Box<PermitPredicate>>;
pub type LocalAfterTurn = dyn Fn(usize, &[String], BudgetUsage) -> CoreResult<bool>;

/// Replays recorded turns with caller-owned hooks, used by the Autopilot loop.
pub fn replay_turns_with_local_hooks(
    data: &PlannedData,
    options: Option<&ReplayGuardrails>,
    guard: Option<&ReplayGuard>,
    progress: &mut ReplayProgress,
    container: Option<&ContainerOptions>,
    before: Option<&LocalBeforeTurn>,
    after: Option<&LocalAfterTurn>,
) -> CoreResult<()> {
    let incremental = before.is_some() || after.is_some();
    let batched_options = if container.is_some() && !incremental {
        options
    } else {
        None
    };
    let connect = container.and_then(|container| container.connect.as_deref());
    let accepted = accepted_turns(&data.turns, batched_options, connect)?;
    let stopped = accepted.stopped;
    for planned in &accepted.turns {
        let number = progress.completed + 1;
        let permits = match before {
            Some(hook) => Some(hook(number)?),
            None => None,
        };
        let files: Vec<String> = planned.turn.iter().map(|(path, _)| path.clone()).collect();
        if let Some(permits) = permits.as_deref()
            && !files.iter().all(|path| permits(path))
        {
            return Err(refusal(
                "outside-path-scope",
                "Replay left the current packet scope.",
            ));
        }
        if incremental
            && let Some(options) = options
            && container.is_some()
        {
            let confirm =
                |wall_time_ms: f64| confirm_container_turn(planned, options, connect, wall_time_ms);
            apply_replay_turn(
                &data.root,
                &planned.turn,
                planned.usage.clone(),
                guard,
                Some(&confirm),
            )?;
        } else {
            apply_replay_turn(
                &data.root,
                &planned.turn,
                planned.usage.clone(),
                guard,
                None,
            )?;
        }
        for path in &files {
            progress.applied.insert(path.clone());
        }
        progress.completed = number;
        if let Some(after) = after
            && after(number, &files, planned.usage.clone())?
        {
            break;
        }
    }
    if let Some(stop) = stopped {
        return Err(reject_budget(&stop));
    }
    Ok(())
}

pub fn run_container_driver_with_hooks(
    file: &str,
    options: Option<&ReplayGuardrails>,
    container: Option<&ContainerOptions>,
    before: Option<&LocalBeforeTurn>,
    after: Option<&LocalAfterTurn>,
    input: &Value,
) -> CoreResult<Value> {
    let driver = json!({"name": "replay", "version": "1"});
    let guard = options.map(guardrails);
    let mut progress = ReplayProgress::default();
    let success = success_output(0.0, String::new());
    let attempt = (|| -> CoreResult<Value> {
        let data = plan(file, input, guard.as_ref())?;
        replay_turns_with_local_hooks(
            &data,
            options,
            guard.as_ref(),
            &mut progress,
            container,
            before,
            after,
        )?;
        let mut files: Vec<String> = progress.applied.iter().cloned().collect();
        sort_js_strings(&mut files);
        let result = make_result(
            &driver,
            &success,
            Some(&files),
            None,
            Some(progress.completed as f64),
        )?;
        let mut output = success.as_object().cloned().unwrap_or_default();
        output.insert("result".into(), result);
        Ok(Value::Object(output))
    })();
    match attempt {
        Ok(output) => Ok(output),
        Err(error) => {
            let message = error.message.clone();
            let stderr = match &guard {
                Some(guard) => guard.redact(&message),
                None => message,
            };
            let output = success_output(1.0, stderr);
            let result = if guard.is_some() {
                let mut files: Vec<String> = progress.applied.iter().cloned().collect();
                sort_js_strings(&mut files);
                make_result(
                    &driver,
                    &output,
                    Some(&files),
                    None,
                    Some(progress.completed as f64),
                )?
            } else {
                make_result(&driver, &output, None, None, None)?
            };
            let mut result_object = result.as_object().cloned().unwrap_or_default();
            result_object.insert("status".into(), Value::String("blocked".into()));
            let stop_reason = if is_refusal(&error) {
                error.code.clone().unwrap_or_else(|| "replay-error".into())
            } else {
                "replay-error".into()
            };
            let mut output_object = output.as_object().cloned().unwrap_or_default();
            output_object.insert("result".into(), Value::Object(result_object));
            output_object.insert("stopReason".into(), Value::String(stop_reason));
            Ok(Value::Object(output_object))
        }
    }
}

// ---------------------------------------------------------------------------
// Replay driver
// ---------------------------------------------------------------------------

fn success_output(exit_code: f64, stderr: String) -> Value {
    let mut object = Map::new();
    object.insert("stdout".into(), Value::String(String::new()));
    object.insert("stderr".into(), Value::String(stderr));
    object.insert("exitCode".into(), js_number_value(exit_code));
    object.insert("signal".into(), Value::Null);
    object.insert("timedOut".into(), Value::Bool(false));
    Value::Object(object)
}

pub struct ReplayDriver {
    file: String,
    options: Option<ReplayGuardrails>,
    container: Option<ContainerOptions>,
}

impl ReplayDriver {
    pub fn file(&self) -> &str {
        &self.file
    }
}

impl AgentDriver for ReplayDriver {
    fn name(&self) -> &str {
        "replay"
    }

    fn detect(&self) -> CoreResult<bool> {
        Ok(true)
    }

    fn version(&self) -> CoreResult<Option<String>> {
        Ok(Some("1".into()))
    }

    fn run(&self, input: &Value) -> CoreResult<Value> {
        let driver = json!({"name": "replay", "version": "1"});
        let guard = self.options.as_ref().map(guardrails);
        let mut progress = ReplayProgress::default();
        let success = success_output(0.0, String::new());
        let attempt = (|| -> CoreResult<Value> {
            let data = plan(&self.file, input, guard.as_ref())?;
            replay_turns(
                &data,
                self.options.as_ref(),
                guard.as_ref(),
                &mut progress,
                self.container.as_ref(),
            )?;
            let mut files: Vec<String> = progress.applied.iter().cloned().collect();
            sort_js_strings(&mut files);
            let result = make_result(
                &driver,
                &success,
                Some(&files),
                None,
                Some(progress.completed as f64),
            )?;
            let mut output = success.as_object().cloned().unwrap_or_default();
            output.insert("result".into(), result);
            Ok(Value::Object(output))
        })();
        match attempt {
            Ok(output) => Ok(output),
            Err(error) => {
                let message = error.message.clone();
                let stderr = match &guard {
                    Some(guard) => guard.redact(&message),
                    None => message,
                };
                let output = success_output(1.0, stderr);
                let result = if guard.is_some() {
                    let mut files: Vec<String> = progress.applied.iter().cloned().collect();
                    sort_js_strings(&mut files);
                    make_result(
                        &driver,
                        &output,
                        Some(&files),
                        None,
                        Some(progress.completed as f64),
                    )?
                } else {
                    make_result(&driver, &output, None, None, None)?
                };
                let mut result_object = result.as_object().cloned().unwrap_or_default();
                result_object.insert("status".into(), Value::String("blocked".into()));
                let stop_reason = if is_refusal(&error) {
                    error.code.clone().unwrap_or_else(|| "replay-error".into())
                } else {
                    "replay-error".into()
                };
                let mut output_object = output.as_object().cloned().unwrap_or_default();
                output_object.insert("result".into(), Value::Object(result_object));
                output_object.insert("stopReason".into(), Value::String(stop_reason));
                Ok(Value::Object(output_object))
            }
        }
    }
}

/// ```typescript
/// createReplayDriver(file: string, options?: ReplayGuardrails)
/// ```
pub fn create_replay_driver(file: &str, options: Option<ReplayGuardrails>) -> ReplayDriver {
    ReplayDriver {
        file: file.to_owned(),
        options,
        container: None,
    }
}

/// ```typescript
/// createContainerReplayDriver(file: string, options: ReplayGuardrails, connect?: ConnectDocker)
/// ```
pub fn create_container_replay_driver(
    file: &str,
    options: ReplayGuardrails,
    connect: Option<Arc<dyn DockerRuntime>>,
) -> ReplayDriver {
    ReplayDriver {
        file: file.to_owned(),
        options: Some(options),
        container: Some(ContainerOptions { connect }),
    }
}

// ---------------------------------------------------------------------------
// Worker staging
// ---------------------------------------------------------------------------

const WORKER_ARCHIVE_BASE64: &str = concat!(
    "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",
    "6n1DHEcubw7Bx/cNg8j/B5ObGG5mhgAA"
);

const REPLAY_WORKER_MODULES: [&str; 7] = [
    "agent-drivers/replay.js",
    "agent-drivers/contract.js",
    "agent-drivers/result.js",
    "autopilot/limits/budget.js",
    "autopilot/limits/config.js",
    "autopilot/limits/scope.js",
    "autopilot/limits/secrets.js",
];

fn decode_base64(text: &str) -> CoreResult<Vec<u8>> {
    fn value(byte: u8) -> Option<u8> {
        Some(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    }
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for byte in text.bytes() {
        if byte == b'=' || byte.is_ascii_whitespace() {
            continue;
        }
        let Some(six) = value(byte) else {
            return Err(JsError::error("Invalid worker archive."));
        };
        buffer = (buffer << 6) | u32::from(six);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

fn worker_archive() -> CoreResult<Vec<u8>> {
    let compressed = decode_base64(WORKER_ARCHIVE_BASE64)?;
    let mut decoder = GzDecoder::new(compressed.as_slice());
    let mut raw = Vec::new();
    decoder
        .read_to_end(&mut raw)
        .map_err(|error| JsError::error(error.to_string()))?;
    Ok(raw)
}

/// ```typescript
/// stageReplayWorker(staging: string): Promise<void>
/// ```
pub fn stage_replay_worker(staging: &str) -> CoreResult<()> {
    let archive = worker_archive()?;
    let mut offset = 0usize;
    let mut staged = 0usize;
    while offset + 2 <= archive.len() {
        let name_length = u16::from_be_bytes([archive[offset], archive[offset + 1]]) as usize;
        offset += 2;
        if offset + name_length + 4 > archive.len() {
            return Err(JsError::error("Invalid worker archive."));
        }
        let name = String::from_utf8_lossy(&archive[offset..offset + name_length]).into_owned();
        offset += name_length;
        let content_length = u32::from_be_bytes([
            archive[offset],
            archive[offset + 1],
            archive[offset + 2],
            archive[offset + 3],
        ]) as usize;
        offset += 4;
        if offset + content_length > archive.len() {
            return Err(JsError::error("Invalid worker archive."));
        }
        let content = &archive[offset..offset + content_length];
        offset += content_length;
        let target = js_join(&[staging, &name]);
        let parent = js_dirname(&target);
        std::fs::create_dir_all(&parent)
            .map_err(|error| port_error(node_fs_error(&error, "mkdir", &parent)))?;
        std::fs::write(&target, content)
            .map_err(|error| port_error(node_fs_error(&error, "open", &target)))?;
        staged += 1;
    }
    if staged != REPLAY_WORKER_MODULES.len() {
        return Err(JsError::error("Invalid worker archive."));
    }
    let package = js_join(&[staging, "package.json"]);
    std::fs::write(&package, r#"{"type":"module"}"#)
        .map_err(|error| port_error(node_fs_error(&error, "open", &package)))?;
    Ok(())
}

/// ```typescript
/// stageWorker(staging: string, turns: readonly PlannedTurn[], config: AutopilotConfig, remaining: number)
/// ```
pub fn stage_worker(
    staging: &str,
    turns: &[PlannedTurn],
    config: &Value,
    remaining: f64,
) -> CoreResult<()> {
    let mut paths: Vec<String> = Vec::new();
    for planned in turns {
        for (path, _) in &planned.turn {
            if !paths.contains(path) {
                paths.push(path.clone());
            }
        }
    }
    let checkout = js_join(&[staging, "checkout"]);
    std::fs::create_dir(&checkout)
        .map_err(|error| port_error(node_fs_error(&error, "mkdir", &checkout)))?;
    for path in &paths {
        let parent = js_dirname(&js_join(&[&checkout, path]));
        std::fs::create_dir_all(&parent)
            .map_err(|error| port_error(node_fs_error(&error, "mkdir", &parent)))?;
    }
    stage_replay_worker(staging)?;
    let recording_turns: Vec<Value> = turns
        .iter()
        .map(|planned| {
            let mut object = Map::new();
            for (path, content) in &planned.turn {
                object.insert(path.clone(), Value::String(content.clone()));
            }
            Value::Object(object)
        })
        .collect();
    let recording_usage: Vec<Value> = turns
        .iter()
        .map(|planned| planned.usage.to_value())
        .collect();
    let recording = json!({
        "schemaVersion": "offing.agent-replay.v1",
        "turns": recording_turns,
        "turnUsage": recording_usage,
    });
    let recording_path = js_join(&[staging, "recording.json"]);
    std::fs::write(
        &recording_path,
        serde_json::to_string(&recording).map_err(|error| JsError::error(error.to_string()))?,
    )
    .map_err(|error| port_error(node_fs_error(&error, "open", &recording_path)))?;

    let budget_config = config.get("budget");
    let run = budget_config.and_then(|value| value.get("run"));
    let turn = budget_config.and_then(|value| value.get("turn"));
    let mut run_object = Map::new();
    run_object.insert("wallTimeMs".into(), js_number_value(remaining));
    for key in ["turns", "tokens", "costCents"] {
        let value = run
            .and_then(|value| value.get(key))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        run_object.insert(key.into(), js_number_value(value));
    }
    let mut turn_object = Map::new();
    for key in ["wallTimeMs", "turns", "tokens", "costCents"] {
        let value = turn
            .and_then(|value| value.get(key))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        turn_object.insert(key.into(), js_number_value(value));
    }
    let mut config_object = Map::new();
    config_object.insert(
        "allowedPaths".into(),
        Value::Array(paths.iter().cloned().map(Value::String).collect()),
    );
    config_object.insert("deniedPaths".into(), Value::Array(Vec::new()));
    config_object.insert("driver".into(), Value::String("replay".into()));
    config_object.insert("tests".into(), Value::Array(Vec::new()));
    config_object.insert("secretEnv".into(), Value::Array(Vec::new()));
    config_object.insert(
        "budget".into(),
        json!({
            "run": Value::Object(run_object),
            "turn": Value::Object(turn_object),
        }),
    );
    let config_path = js_join(&[staging, "config.json"]);
    std::fs::write(
        &config_path,
        serde_json::to_string(&Value::Object(config_object))
            .map_err(|error| JsError::error(error.to_string()))?,
    )
    .map_err(|error| port_error(node_fs_error(&error, "open", &config_path)))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Agent proposals
// ---------------------------------------------------------------------------

/// Only regular, scoped text files may enter the prompt. Worktree links and secret-bearing files stay out.
pub fn read_proposal_files(
    tree: &str,
    paths: &[String],
    contains_secret: &dyn Fn(&str) -> bool,
) -> CoreResult<Vec<(String, String)>> {
    let root = realpath(tree)?;
    let mut files: Vec<(String, String)> = Vec::new();
    let mut left: usize = 48 * 1024;
    for path in paths {
        if contains_secret(path) {
            continue;
        }
        if !matches!(inside(&root, path), Ok(true)) {
            continue;
        }
        let file_path = js_join(&[&root, path]);
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(O_NOFOLLOW | O_NONBLOCK);
        }
        let mut file = match options.open(&file_path) {
            Ok(file) => file,
            Err(_) => continue,
        };
        let info = match file.metadata() {
            Ok(info) => info,
            Err(_) => continue,
        };
        if !info.is_file() || info.len() > left as u64 {
            continue;
        }
        let mut buffer = vec![0u8; info.len() as usize];
        let bytes_read = file
            .read(&mut buffer)
            .map_err(|error| port_error(node_fs_error(&error, "read", &file_path)))?;
        let content = String::from_utf8_lossy(&buffer[..bytes_read]).into_owned();
        if content.contains('\0') || content.contains('\u{FFFD}') || contains_secret(&content) {
            continue;
        }
        files.push((path.clone(), content));
        left -= bytes_read;
    }
    Ok(files)
}

fn proposal_entries(proposal: &Value) -> CoreResult<Vec<(String, String)>> {
    let Some(items) = proposal.as_array() else {
        return Err(JsError::error("Invalid edit proposal."));
    };
    if items.len() > 64 {
        return Err(JsError::error("Invalid edit proposal."));
    }
    let mut entries: Vec<(String, String)> = Vec::with_capacity(items.len());
    for item in items {
        let Some(entry) = record(item) else {
            return Err(JsError::error("Invalid edit proposal."));
        };
        let (Some(path), Some(content)) = (
            entry.get("path").and_then(Value::as_str),
            entry.get("content").and_then(Value::as_str),
        ) else {
            return Err(JsError::error("Invalid edit proposal."));
        };
        entries.push((path.to_owned(), content.to_owned()));
    }
    let paths = Value::Array(
        entries
            .iter()
            .map(|(path, _)| Value::String(path.clone()))
            .collect(),
    );
    if !valid_paths(&paths) {
        return Err(JsError::error("Invalid edit proposal paths."));
    }
    Ok(entries)
}

/// Applies one proposed edit set within the scope and budget, returning the stop reason and touched files.
pub fn apply_agent_proposal(
    tree: &str,
    proposal: &Value,
    permits: &dyn Fn(&str) -> bool,
    contains_secret: &dyn Fn(&str) -> bool,
    meter: &dyn Meter,
) -> CoreResult<Value> {
    let root = realpath(tree)?;
    let turn = proposal_entries(proposal)?;
    for (path, content) in &turn {
        if !permits(path) || !inside(&root, path)? {
            return Err(JsError::error(
                "Agent proposal exceeded the current file scope.",
            ));
        }
        if contains_secret(path) || contains_secret(content) {
            return Err(JsError::error("Agent proposal contained a secret."));
        }
        destination_mode(&js_join(&[&root, path]))?;
    }
    let stop = apply_guarded(&root, &turn, meter)?;
    let files: Vec<Value> = turn
        .iter()
        .map(|(path, _)| Value::String(path.clone()))
        .collect();
    let mut output = Map::new();
    output.insert(
        "stop".into(),
        stop.map(Value::String).unwrap_or(Value::Null),
    );
    output.insert("files".into(), Value::Array(files));
    Ok(Value::Object(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::autopilot::limits::config::parse_autopilot_config;
    use serde_json::json;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_dir(prefix: &str) -> String {
        temporary_directory(&std::env::temp_dir().to_string_lossy(), prefix).unwrap()
    }

    fn cleanup(path: &str) {
        let _ = std::fs::remove_dir_all(path);
    }

    fn config(value: Value) -> Value {
        parse_autopilot_config(Some(&value)).unwrap()
    }

    fn write_file(path: &str, content: &str) {
        if let Some(parent) = Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(path, content).unwrap();
    }

    fn recording(root: &str, value: Value) -> String {
        let file = js_join(&[root, "turns.json"]);
        write_file(&file, &serde_json::to_string(&value).unwrap());
        file
    }

    fn input(root: &str, allowed: Option<Vec<&str>>) -> Value {
        match allowed {
            Some(paths) => json!({
                "worktreePath": root,
                "prompt": "",
                "timeoutMs": 1000,
                "allowedPaths": paths,
            }),
            None => json!({"worktreePath": root, "prompt": "", "timeoutMs": 1000}),
        }
    }

    struct CounterMeter {
        checks: AtomicUsize,
        finish_stop: Option<String>,
    }

    impl Meter for CounterMeter {
        fn check(&self) -> Option<String> {
            self.checks.fetch_add(1, Ordering::SeqCst);
            None
        }

        fn finish(&self) -> Option<String> {
            self.finish_stop.clone()
        }
    }

    #[test]
    fn unguarded_replay_applies_every_turn_and_rejects_unapproved_paths_first() {
        let root = temp_dir("offing-replay-test-");
        write_file(&js_join(&[&root, "example.txt"]), "before\n");
        let file = recording(
            &root,
            json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [
                    {"example.txt": "middle\n"},
                    {"example.txt": "after\n"}
                ]
            }),
        );
        let driver = create_replay_driver(&file, None);
        let output = driver
            .run(&input(&root, Some(vec!["example.txt"])))
            .unwrap();
        assert_eq!(output["exitCode"], 0);
        assert_eq!(output["result"]["status"], "completed");
        assert_eq!(output["result"]["filesTouched"], json!(["example.txt"]));
        assert_eq!(output["result"]["turns"], 2);
        assert_eq!(
            std::fs::read_to_string(js_join(&[&root, "example.txt"])).unwrap(),
            "after\n"
        );

        let bad_file = js_join(&[&root, "bad.json"]);
        write_file(
            &bad_file,
            &json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [{"example.txt": "do not change", "other.txt": "must be blocked"}]
            })
            .to_string(),
        );
        let blocked = create_replay_driver(&bad_file, None)
            .run(&input(&root, Some(vec!["example.txt"])))
            .unwrap();
        assert_eq!(blocked["result"]["status"], "blocked");
        assert_eq!(blocked["stopReason"], "outside-path-scope");
        assert_eq!(
            std::fs::read_to_string(js_join(&[&root, "example.txt"])).unwrap(),
            "after\n"
        );
        write_file(
            &bad_file,
            &json!({"schemaVersion": "invalid", "turns": []}).to_string(),
        );
        let invalid = create_replay_driver(&bad_file, None)
            .run(&input(&root, Some(vec!["example.txt"])))
            .unwrap();
        assert_eq!(invalid["stopReason"], "replay-error");
        assert!(
            invalid["stderr"]
                .as_str()
                .unwrap()
                .contains("Expected offing.agent-replay")
        );
        cleanup(&root);
    }

    #[cfg(unix)]
    #[test]
    fn symlink_destination_is_refused_without_touching_the_target() {
        let root = temp_dir("offing-replay-symlink-");
        let tree = js_join(&[&root, "work"]);
        std::fs::create_dir(&tree).unwrap();
        let target = js_join(&[&root, "outside.txt"]);
        write_file(&target, "safe");
        std::os::unix::fs::symlink(&target, js_join(&[&tree, "example.txt"])).unwrap();
        let file = recording(
            &root,
            json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [{"example.txt": "after\n"}]
            }),
        );
        let output = create_replay_driver(&file, None)
            .run(&input(&tree, Some(vec!["example.txt"])))
            .unwrap();
        assert_eq!(output["result"]["status"], "blocked");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "safe");
        cleanup(&root);
    }

    #[test]
    fn guarded_replay_refuses_scope_and_secret_edits_before_writing() {
        let root = temp_dir("offing-replay-guard-");
        let marked = "value-from-parent-env";
        let shaped = format!("ghp_{}", "x".repeat(36));
        let source = js_join(&[&root, "example.txt"]);
        write_file(&source, "before");
        let file = js_join(&[&root, "turns.json"]);
        let cases = [
            (json!({"new.txt": "unexpected"}), "outside its scope"),
            (json!({".env.ci": "private"}), "outside its scope"),
            (json!({"example.txt": marked}), "secret in a replay turn"),
            (json!({"example.txt": shaped}), "secret in a replay turn"),
        ];
        for (edit, diagnostic) in cases {
            write_file(
                &file,
                &json!({
                    "schemaVersion": "offing.agent-replay.v1",
                    "turns": [{"example.txt": "after"}, edit]
                })
                .to_string(),
            );
            let options = ReplayGuardrails {
                config: config(json!({"secretEnv": ["PRIVATE_ENV"]})),
                packets: vec![json!({"affectedFiles": ["example.txt", ".env.ci"]})],
                test_files: vec![],
                environment: Some(json!({"PRIVATE_ENV": marked})),
                ..Default::default()
            };
            let output = create_replay_driver(&file, Some(options))
                .run(&input(&root, None))
                .unwrap();
            assert_eq!(output["result"]["status"], "blocked");
            assert!(
                output["stderr"].as_str().unwrap().contains(diagnostic),
                "{output}"
            );
            let encoded = serde_json::to_string(&output).unwrap();
            assert!(!encoded.contains(marked));
            assert!(!encoded.contains(&shaped));
            assert_eq!(std::fs::read_to_string(&source).unwrap(), "before");
            assert!(!Path::new(&js_join(&[&root, ".env.ci"])).exists());
        }
        cleanup(&root);
    }

    #[test]
    fn guarded_replay_retains_accepted_turn_and_stops_on_the_next_budget_limit() {
        let root = temp_dir("offing-replay-budget-");
        let source = js_join(&[&root, "example.txt"]);
        write_file(&source, "before");
        let file = recording(
            &root,
            json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [
                    {"example.txt": "first accepted turn"},
                    {"example.txt": "forbidden second turn"}
                ]
            }),
        );
        let options = ReplayGuardrails {
            config: config(json!({"budget": {"run": {"turns": 1, "costCents": 0}}})),
            packets: vec![],
            test_files: vec!["example.txt".into()],
            environment: Some(json!({})),
            now: Some(Arc::new(|| 0.0)),
            ..Default::default()
        };
        let output = create_replay_driver(&file, Some(options))
            .run(&input(&root, None))
            .unwrap();
        assert_eq!(output["result"]["status"], "blocked");
        assert_eq!(output["result"]["filesTouched"], json!(["example.txt"]));
        assert_eq!(output["result"]["turns"], 1);
        assert_eq!(output["stopReason"], "run.turns");
        assert!(
            output["stderr"]
                .as_str()
                .unwrap()
                .contains("budget stopped the run at run.turns")
        );
        assert_eq!(
            std::fs::read_to_string(&source).unwrap(),
            "first accepted turn"
        );
        cleanup(&root);
    }

    #[test]
    fn turn_that_overshoots_wall_time_rolls_back_every_write() {
        let root = temp_dir("offing-replay-walltime-");
        let source = js_join(&[&root, "example.txt"]);
        write_file(&source, "before");
        let file = recording(
            &root,
            json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [{"example.txt": "after", "new.txt": "new"}]
            }),
        );
        let calls = Arc::new(AtomicUsize::new(0));
        let clock = calls.clone();
        let options = ReplayGuardrails {
            config: config(
                json!({"budget": {"run": {"wallTimeMs": 100}, "turn": {"wallTimeMs": 10}}}),
            ),
            packets: vec![],
            test_files: vec!["example.txt".into(), "new.txt".into()],
            environment: Some(json!({})),
            now: Some(Arc::new(move || {
                let next = clock.fetch_add(1, Ordering::SeqCst) + 1;
                if next < 14 { 0.0 } else { 11.0 }
            })),
            ..Default::default()
        };
        let output = create_replay_driver(&file, Some(options))
            .run(&input(&root, None))
            .unwrap();
        assert_eq!(output["result"]["status"], "blocked");
        assert_eq!(output["stopReason"], "turn.wallTimeMs");
        assert_eq!(output["result"]["filesTouched"], json!([]));
        assert_eq!(std::fs::read_to_string(&source).unwrap(), "before");
        assert!(!Path::new(&js_join(&[&root, "new.txt"])).exists());
        cleanup(&root);
    }

    #[test]
    fn apply_guarded_rolls_back_on_finish_stop_and_restores_modes() {
        let root = temp_dir("offing-replay-guarded-");
        let existing = js_join(&[&root, "example.txt"]);
        write_file(&existing, "old");
        let new_file = js_join(&[&root, "new.txt"]);
        let meter = CounterMeter {
            checks: AtomicUsize::new(0),
            finish_stop: Some("run.tokens".into()),
        };
        let turn = vec![
            ("example.txt".to_string(), "new".to_string()),
            ("new.txt".to_string(), "created".to_string()),
        ];
        let stop = apply_guarded(&root, &turn, &meter).unwrap();
        assert_eq!(stop.as_deref(), Some("run.tokens"));
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "old");
        assert!(!Path::new(&new_file).exists());
        assert!(meter.checks.load(Ordering::SeqCst) >= 4);

        let ok_meter = CounterMeter {
            checks: AtomicUsize::new(0),
            finish_stop: None,
        };
        let stop = apply_guarded(&root, &turn, &ok_meter).unwrap();
        assert_eq!(stop, None);
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(&new_file).unwrap(), "created");
        cleanup(&root);
    }

    struct FakeDocker {
        state: Arc<Mutex<FakeResult>>,
    }

    struct FakeResult {
        worker: Result<WorkerResult, String>,
        events: Vec<String>,
        staging: Option<String>,
        recording: Option<String>,
        config_text: Option<String>,
        eval: Option<String>,
        image: Option<String>,
        source: Option<Vec<u8>>,
        timeout: Option<f64>,
    }

    impl FakeDocker {
        fn new(worker: Result<WorkerResult, String>) -> Arc<Self> {
            Arc::new(Self {
                state: Arc::new(Mutex::new(FakeResult {
                    worker,
                    events: Vec::new(),
                    staging: None,
                    recording: None,
                    config_text: None,
                    eval: None,
                    image: None,
                    source: None,
                    timeout: None,
                })),
            })
        }
    }

    struct FakeSession {
        state: Arc<Mutex<FakeResult>>,
    }

    impl DockerSession for FakeSession {
        fn prepare_image(&self, timeout_ms: f64) -> CoreResult<String> {
            self.state.lock().unwrap().timeout = Some(timeout_ms);
            Ok("image:npm".into())
        }

        fn archive_tree(&self, staging: &str) -> CoreResult<Vec<u8>> {
            let mut state = self.state.lock().unwrap();
            state.events.push("archive".into());
            state.staging = Some(staging.to_owned());
            state.recording = std::fs::read_to_string(js_join(&[staging, "recording.json"])).ok();
            state.config_text = std::fs::read_to_string(js_join(&[staging, "config.json"])).ok();
            assert_eq!(
                std::fs::read_to_string(js_join(&[staging, "package.json"])).unwrap(),
                r#"{"type":"module"}"#
            );
            Ok(b"archive".to_vec())
        }

        fn sandbox(
            &self,
            image: &str,
            source: &[u8],
            eval: &str,
            timeout_ms: f64,
        ) -> CoreResult<WorkerResult> {
            let mut state = self.state.lock().unwrap();
            state.events.push("container".into());
            state.image = Some(image.to_owned());
            state.source = Some(source.to_vec());
            state.eval = Some(eval.to_owned());
            state.timeout = Some(timeout_ms);
            match &state.worker {
                Ok(worker) => Ok(worker.clone()),
                Err(message) => Err(JsError::error(message.clone())),
            }
        }
    }

    impl DockerRuntime for FakeDocker {
        fn connect(&self, _folder: &str) -> CoreResult<Box<dyn DockerSession>> {
            {
                let mut state = self.state.lock().unwrap();
                state.events.push("connect".into());
            }
            Ok(Box::new(FakeSession {
                state: Arc::clone(&self.state),
            }))
        }
    }

    fn receipt(completed: usize, stopped: Value, files: Value) -> Vec<u8> {
        json!({"completed": completed, "stopped": stopped, "files": files})
            .to_string()
            .into_bytes()
    }

    #[test]
    fn container_replay_accepts_only_matching_receipts() {
        let root = temp_dir("offing-replay-container-");
        let target = js_join(&[&root, "project.txt"]);
        write_file(&target, "before\n");
        let after = "after\n";
        let hash = format!("{:x}", Sha256::digest(after.as_bytes()));
        let file = recording(
            &root,
            json!({"schemaVersion": "offing.agent-replay.v1", "turns": [{"project.txt": after}]}),
        );
        let options = ReplayGuardrails {
            config: config(json!({"allowedPaths": ["project.txt"]})),
            packets: vec![],
            test_files: vec![],
            environment: Some(json!({})),
            ..Default::default()
        };
        for (worker_stdout, expected_reason) in [
            (
                receipt(0, Value::Null, json!([])),
                "container-runtime-unavailable",
            ),
            (
                receipt(1, json!("unexpected"), json!([["project.txt", hash]])),
                "container-runtime-unavailable",
            ),
            (
                receipt(1, Value::Null, json!([["project.txt", "0".repeat(64)]])),
                "container-runtime-unavailable",
            ),
        ] {
            let docker = FakeDocker::new(Ok(WorkerResult {
                exit_code: 0,
                stdout: worker_stdout,
                stderr: b"secret".to_vec(),
            }));
            let driver = create_container_replay_driver(
                &file,
                options.clone(),
                Some(docker as Arc<dyn DockerRuntime>),
            );
            let output = driver.run(&input(&root, None)).unwrap();
            assert_eq!(output["stopReason"], expected_reason);
            assert!(!output["stderr"].as_str().unwrap().contains("secret"));
            assert_eq!(std::fs::read_to_string(&target).unwrap(), "before\n");
        }
        let failed_connect = FakeDocker::new(Err("secret".into()));
        let driver = create_container_replay_driver(
            &file,
            options.clone(),
            Some(failed_connect as Arc<dyn DockerRuntime>),
        );
        let output = driver.run(&input(&root, None)).unwrap();
        assert_eq!(output["stopReason"], "container-runtime-unavailable");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "before\n");

        let stopped_docker = FakeDocker::new(Ok(WorkerResult {
            exit_code: 0,
            stdout: receipt(1, json!("run.tokens"), json!([["project.txt", hash]])),
            stderr: Vec::new(),
        }));
        let driver = create_container_replay_driver(
            &file,
            options.clone(),
            Some(stopped_docker.clone() as Arc<dyn DockerRuntime>),
        );
        let stopped = driver.run(&input(&root, None)).unwrap();
        assert_eq!(stopped["stopReason"], "run.tokens");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), after);
        let state = stopped_docker.state.lock().unwrap();
        assert_eq!(state.image.as_deref(), Some("image:npm"));
        assert_eq!(state.source.as_deref(), Some(&b"archive"[..]));
        assert!(
            state
                .eval
                .as_deref()
                .unwrap()
                .contains("createReplayDriver(\"./recording.json\"")
        );
        assert!(
            state
                .recording
                .as_deref()
                .unwrap()
                .contains("\"project.txt\":\"after\\n\"")
        );
        assert!(
            state
                .config_text
                .as_deref()
                .unwrap()
                .contains("\"driver\":\"replay\"")
        );
        assert_eq!(
            state
                .events
                .iter()
                .filter(|event| *event == "container")
                .count(),
            1
        );
        drop(state);

        let success_docker = FakeDocker::new(Ok(WorkerResult {
            exit_code: 0,
            stdout: receipt(1, Value::Null, json!([["project.txt", hash]])),
            stderr: Vec::new(),
        }));
        let driver = create_container_replay_driver(
            &file,
            options,
            Some(success_docker as Arc<dyn DockerRuntime>),
        );
        let success = driver.run(&input(&root, None)).unwrap();
        assert_eq!(success["exitCode"], 0);
        cleanup(&root);
    }

    #[test]
    fn container_failure_is_reported_unavailable_without_leaking_stderr() {
        let root = temp_dir("offing-replay-container-fail-");
        let target = js_join(&[&root, "project.txt"]);
        write_file(&target, "before\n");
        let file = recording(
            &root,
            json!({"schemaVersion": "offing.agent-replay.v1", "turns": [{"project.txt": "after\n"}]}),
        );
        let options = ReplayGuardrails {
            config: config(json!({"allowedPaths": ["project.txt"]})),
            packets: vec![],
            test_files: vec![],
            environment: Some(json!({})),
            ..Default::default()
        };
        let docker = FakeDocker::new(Err("value-from-parent-env".into()));
        let driver =
            create_container_replay_driver(&file, options, Some(docker as Arc<dyn DockerRuntime>));
        let output = driver.run(&input(&root, None)).unwrap();
        assert_eq!(output["stopReason"], "container-runtime-unavailable");
        assert!(
            !serde_json::to_string(&output)
                .unwrap()
                .contains("value-from-parent-env")
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "before\n");
        cleanup(&root);
    }

    #[test]
    fn incremental_container_replay_verifies_turn_before_editing_and_keeps_budget() {
        let root = temp_dir("offing-replay-incremental-");
        let target = js_join(&[&root, "project.txt"]);
        write_file(&target, "before\n");
        let first = "first\n";
        let digest = format!("{:x}", Sha256::digest(first.as_bytes()));
        let file = recording(
            &root,
            json!({
                "schemaVersion": "offing.agent-replay.v1",
                "turns": [
                    {"project.txt": first},
                    {"project.txt": "second\n"}
                ],
                "turnUsage": [
                    {"turns": 1, "tokens": 2, "costCents": 0},
                    {"turns": 1, "tokens": 2, "costCents": 0}
                ]
            }),
        );
        let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let seen = events.clone();
        let docker = FakeDocker::new(Ok(WorkerResult {
            exit_code: 0,
            stdout: receipt(1, Value::Null, json!([["project.txt", digest]])),
            stderr: Vec::new(),
        }));
        let options = ReplayGuardrails {
            config: config(
                json!({"allowedPaths": ["project.txt"], "budget": {"run": {"tokens": 3}}}),
            ),
            packets: vec![],
            test_files: vec![],
            environment: Some(json!({})),
            before_turn: Some(Arc::new(move |number| {
                seen.lock().unwrap().push(format!("before-{number}"));
                Ok(Box::new(|path: &str| path == "project.txt"))
            })),
            after_turn: Some(Arc::new({
                let events = events.clone();
                let target = target.clone();
                move |number, files, _usage| {
                    events.lock().unwrap().push(format!("after-{number}"));
                    assert_eq!(files, ["project.txt".to_string()]);
                    assert_eq!(std::fs::read_to_string(&target).unwrap(), "first\n");
                    Ok(false)
                }
            })),
            ..Default::default()
        };
        let driver = create_container_replay_driver(
            &file,
            options,
            Some(docker.clone() as Arc<dyn DockerRuntime>),
        );
        let result = driver.run(&input(&root, None)).unwrap();
        assert_eq!(result["stopReason"], "run.tokens");
        assert_eq!(result["result"]["turns"], 1);
        {
            let list = events.lock().unwrap().clone();
            assert_eq!(list, ["before-1", "after-1", "before-2"]);
            let mut combined = list;
            combined.insert(1, "container".into());
            assert_eq!(combined, ["before-1", "container", "after-1", "before-2"]);
            let docker_events = docker.state.lock().unwrap().events.clone();
            assert_eq!(
                docker_events
                    .iter()
                    .filter(|event| *event == "container")
                    .count(),
                1
            );
        }
        assert_eq!(std::fs::read_to_string(&target).unwrap(), first);
        cleanup(&root);
    }

    #[test]
    fn stage_worker_writes_recording_config_and_module_files() {
        let root = temp_dir("offing-replay-stage-");
        let staging = js_join(&[&root, "source"]);
        std::fs::create_dir(&staging).unwrap();
        let planned = vec![PlannedTurn {
            turn: vec![("dir/a.txt".into(), "one\n".into())],
            usage: BudgetUsage {
                turns: 1.0,
                tokens: 2.0,
                cost_cents: 3.0,
            },
        }];
        let cfg = config(json!({
            "budget": {
                "run": {"wallTimeMs": 100, "turns": 4, "tokens": 500, "costCents": 50},
                "turn": {"wallTimeMs": 50, "turns": 1, "tokens": 100, "costCents": 5}
            }
        }));
        stage_worker(&staging, &planned, &cfg, 90.0).unwrap();
        assert_eq!(
            std::fs::read_to_string(js_join(&[&staging, "recording.json"])).unwrap(),
            r#"{"schemaVersion":"offing.agent-replay.v1","turns":[{"dir/a.txt":"one\n"}],"turnUsage":[{"turns":1,"tokens":2,"costCents":3}]}"#
        );
        assert_eq!(
            std::fs::read_to_string(js_join(&[&staging, "config.json"])).unwrap(),
            r#"{"allowedPaths":["dir/a.txt"],"deniedPaths":[],"driver":"replay","tests":[],"secretEnv":[],"budget":{"run":{"wallTimeMs":90,"turns":4,"tokens":500,"costCents":50},"turn":{"wallTimeMs":50,"turns":1,"tokens":100,"costCents":5}}}"#
        );
        assert!(Path::new(&js_join(&[&staging, "checkout/dir"])).is_dir());
        assert!(Path::new(&js_join(&[&staging, "agent-drivers/replay.js"])).is_file());
        assert!(Path::new(&js_join(&[&staging, "autopilot/limits/secrets.js"])).is_file());
        cleanup(&root);
    }

    #[test]
    fn read_proposal_files_keeps_only_regular_scoped_text_files() {
        let root = temp_dir("offing-replay-proposals-");
        let tree = js_join(&[&root, "tree"]);
        std::fs::create_dir(&tree).unwrap();
        write_file(&js_join(&[&tree, "a.txt"]), "alpha\n");
        write_file(&js_join(&[&tree, "binary.txt"]), "a\0b");
        write_file(&js_join(&[&tree, "replacement.txt"]), "a\u{FFFD}b");
        write_file(&js_join(&[&tree, "secret.txt"]), "ghp_secret");
        let outside = js_join(&[&root, "outside.txt"]);
        write_file(&outside, "outside");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, js_join(&[&tree, "link.txt"])).unwrap();
        write_file(&js_join(&[&tree, "big.txt"]), &"x".repeat(49 * 1024));
        let paths = vec![
            "a.txt".to_string(),
            "binary.txt".to_string(),
            "replacement.txt".to_string(),
            "secret.txt".to_string(),
            "link.txt".to_string(),
            "big.txt".to_string(),
            "missing.txt".to_string(),
        ];
        let files = read_proposal_files(&tree, &paths, &|value| value.contains("ghp_")).unwrap();
        assert_eq!(files, vec![("a.txt".to_string(), "alpha\n".to_string())]);
        cleanup(&root);
    }

    #[test]
    fn apply_agent_proposal_checks_scope_secrets_and_meter() {
        let root = temp_dir("offing-replay-agent-");
        let tree = js_join(&[&root, "tree"]);
        std::fs::create_dir(&tree).unwrap();
        write_file(&js_join(&[&tree, "example.txt"]), "before");
        let proposal = json!([
            {"path": "example.txt", "content": "after"},
            {"path": "new.txt", "content": "new"}
        ]);
        let ok = || CounterMeter {
            checks: AtomicUsize::new(0),
            finish_stop: None,
        };
        let meter = ok();
        let applied = apply_agent_proposal(
            &tree,
            &proposal,
            &|path| path == "example.txt" || path == "new.txt",
            &|value| value.contains("secret"),
            &meter,
        )
        .unwrap();
        assert_eq!(applied["stop"], Value::Null);
        assert_eq!(applied["files"], json!(["example.txt", "new.txt"]));
        assert_eq!(
            std::fs::read_to_string(js_join(&[&tree, "example.txt"])).unwrap(),
            "after"
        );

        let scope_error = apply_agent_proposal(
            &tree,
            &proposal,
            &|path| path == "example.txt",
            &|_| false,
            &ok(),
        )
        .unwrap_err();
        assert_eq!(
            scope_error.message,
            "Agent proposal exceeded the current file scope."
        );
        let secret = json!([{"path": "example.txt", "content": "secret value"}]);
        let secret_error = apply_agent_proposal(
            &tree,
            &secret,
            &|_| true,
            &|value| value.contains("secret"),
            &ok(),
        )
        .unwrap_err();
        assert_eq!(secret_error.message, "Agent proposal contained a secret.");
        let invalid_paths = json!([
            {"path": "../outside", "content": "x"},
            {"path": "example.txt", "content": "y"}
        ]);
        let path_error =
            apply_agent_proposal(&tree, &invalid_paths, &|_| true, &|_| false, &ok()).unwrap_err();
        assert_eq!(path_error.message, "Invalid edit proposal paths.");
        let rollback_meter = CounterMeter {
            checks: AtomicUsize::new(0),
            finish_stop: Some("turn.wallTimeMs".into()),
        };
        let rolled = apply_agent_proposal(
            &tree,
            &json!({"not": "array"}),
            &|_| true,
            &|_| false,
            &rollback_meter,
        )
        .unwrap_err();
        assert_eq!(rolled.message, "Invalid edit proposal.");
        write_file(&js_join(&[&tree, "example.txt"]), "before");
        std::fs::remove_file(js_join(&[&tree, "new.txt"])).unwrap();
        let stopped =
            apply_agent_proposal(&tree, &proposal, &|_| true, &|_| false, &rollback_meter).unwrap();
        assert_eq!(stopped["stop"], "turn.wallTimeMs");
        assert!(!Path::new(&js_join(&[&tree, "new.txt"])).exists());
        cleanup(&root);
    }
}

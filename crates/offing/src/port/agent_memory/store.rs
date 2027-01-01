//! Port of `src/agent-memory/store.ts`.

use crate::port::cache_paths::default_cache_directory;
use crate::port::collation::locale_compare;
use crate::port::offing_error::{PortError, PortResult, js_join, js_resolve, js_trim};
use crate::port::required::JsError;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::events::{
    AGENT_EVENT_SCHEMA_VERSION, digest, format_iso_time, is_agent_event, parse_js_time_ms,
};

/// The most events one project keeps; each is bounded by the schema, so this also bounds the size on disk.
pub const MAX_EVENTS: usize = 1000;
pub const DEFAULT_RETENTION_DAYS: f64 = 30.0;
const MAX_EVENT_BYTES: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct StoreOptions {
    pub env: Option<Value>,
    pub now: Option<DateTime<Utc>>,
}

impl StoreOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_env(mut self, env: Value) -> Self {
        self.env = Some(env);
        self
    }

    pub fn with_now(mut self, now: DateTime<Utc>) -> Self {
        self.now = Some(now);
        self
    }

    pub fn now_ms(&self) -> i64 {
        self.now
            .map(|time| time.timestamp_millis())
            .unwrap_or_else(|| Utc::now().timestamp_millis())
    }

    pub fn env_or_process(&self) -> Value {
        self.env.clone().unwrap_or_else(process_env_json)
    }
}

pub fn process_env_json() -> Value {
    let mut map = Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

pub fn env_value<'a>(env: Option<&'a Value>, key: &str) -> Option<&'a str> {
    env.and_then(|value| value.get(key)).and_then(Value::as_str)
}

fn js_error(error: JsError) -> PortError {
    match error.code {
        Some(code) => PortError::named(&error.name, &code, error.message),
        None => PortError::plain(error.message),
    }
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn homedir() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
}

/// The repository root holding `path`, so a hook running in a subfolder reaches the same project.
pub fn project_root(path: &str) -> PortResult<String> {
    let resolved = js_resolve(&[path]);
    let start = fs::canonicalize(&resolved)
        .map_err(|error| crate::port::offing_error::node_fs_error(&error, "realpath", &resolved))?;
    let start_text = path_text(&start);
    let home = homedir();
    let mut directory = start;
    loop {
        let current = path_text(&directory);
        // A dotfiles repository in the home folder must not merge every project under it into one.
        if current != home && directory.join(".git").exists() {
            return Ok(current);
        }
        match directory.parent() {
            Some(parent) if parent != directory.as_path() => directory = parent.to_path_buf(),
            _ => return Ok(start_text),
        }
    }
}

pub fn project_id(root: &str) -> PortResult<String> {
    Ok(digest(&[project_root(root)?]))
}

/// One project's memory, in the user's own cache directory and never inside the repository.
pub fn memory_directory(root: &str, env: Option<&Value>) -> PortResult<String> {
    let process_env;
    let env = match env {
        Some(env) => env,
        None => {
            process_env = process_env_json();
            &process_env
        }
    };
    let cache = default_cache_directory(Some(env), None, None).map_err(js_error)?;
    Ok(js_join(&[&cache, "agent-memory", &project_id(root)?]))
}

pub fn marker(directory: &str) -> String {
    js_join(&[directory, "enabled"])
}

pub fn is_memory_enabled(root: &str, env: Option<&Value>) -> PortResult<bool> {
    let directory = memory_directory(root, env)?;
    let marker = marker(&directory);
    Ok(fs::metadata(marker).is_ok())
}

pub(crate) fn create_dir_0700(path: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(crate) fn write_file_0600(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn enable_memory(root: &str, env: Option<&Value>) -> PortResult<String> {
    let directory = memory_directory(root, env)?;
    let events = Path::new(&directory).join("events");
    create_dir_0700(&events).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "mkdir", &path_text(&events))
    })?;
    let marker_path = marker(&directory);
    write_file_0600(Path::new(&marker_path), b"")
        .map_err(|error| crate::port::offing_error::node_fs_error(&error, "open", &marker_path))?;
    Ok(directory)
}

/// Removes this project's records and its opt-in; other projects are untouched.
pub fn clear_memory(root: &str, env: Option<&Value>) -> PortResult<bool> {
    let directory = memory_directory(root, env)?;
    let path = Path::new(&directory);
    let existed = path.exists();
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            let _ = fs::remove_dir_all(path);
        }
        Ok(_) => {
            let _ = fs::remove_file(path);
        }
        Err(_) => {}
    }
    Ok(existed)
}

pub fn parse_event(text: &str) -> Option<Value> {
    serde_json::from_str::<Value>(text)
        .ok()
        .filter(is_agent_event)
}

fn js_number_text(text: Option<&str>) -> f64 {
    let Some(text) = text else {
        return f64::NAN;
    };
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if trimmed.eq_ignore_ascii_case("nan") {
        return f64::NAN;
    }
    // Rust's parser accepts `inf` and `nan` spellings JavaScript rejects.
    if trimmed
        .chars()
        .any(|character| matches!(character, 'i' | 'I' | 'n' | 'N'))
    {
        return f64::NAN;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

pub fn retention_ms(env: Option<&Value>) -> f64 {
    let days = js_number_text(env_value(env, "OFFING_AGENT_MEMORY_DAYS"));
    (if days > 0.0 {
        days
    } else {
        DEFAULT_RETENTION_DAYS
    }) * 86_400_000.0
}

pub struct Stored {
    pub file: String,
    pub event: Value,
}

pub struct LoadResult {
    pub stored: Vec<Stored>,
    pub malformed: usize,
}

fn js_tail(text: &str, count: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = units.len().saturating_sub(count);
    String::from_utf16_lossy(&units[start..])
}

fn event_time(event: &Value) -> Option<i64> {
    event
        .get("at")
        .and_then(Value::as_str)
        .and_then(parse_js_time_ms)
}

/// Reads the live events and deletes the expired ones; unreadable files are counted, not repaired.
pub fn load(directory: &str, options: &StoreOptions) -> PortResult<LoadResult> {
    let events_directory = Path::new(directory).join("events");
    let env = options.env_or_process();
    let oldest = options.now_ms() as f64 - retention_ms(Some(&env));
    let entries = match fs::read_dir(&events_directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(LoadResult {
                stored: Vec::new(),
                malformed: 0,
            });
        }
        Err(error) => {
            return Err(crate::port::offing_error::node_fs_error(
                &error,
                "scandir",
                &path_text(&events_directory),
            ));
        }
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let expected_project = js_tail(directory, 64);
    let mut stored = Vec::new();
    let mut malformed = 0usize;
    for name in names {
        let file = events_directory.join(&name);
        let Ok(bytes) = fs::read(&file) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let event = if text.encode_utf16().count() > MAX_EVENT_BYTES {
            None
        } else {
            parse_event(&text)
        };
        let valid_project = event
            .as_ref()
            .and_then(|event| event.get("projectId"))
            .and_then(Value::as_str)
            == Some(expected_project.as_str());
        let Some(event) = event.filter(|_| valid_project) else {
            malformed += 1;
            continue;
        };
        let expired = event_time(&event)
            .map(|time| (time as f64) < oldest)
            .unwrap_or(false);
        if expired {
            let _ = fs::remove_file(&file);
        } else {
            stored.push(Stored {
                file: path_text(&file),
                event,
            });
        }
    }
    Ok(LoadResult { stored, malformed })
}

fn event_at(event: &Value) -> &str {
    event.get("at").and_then(Value::as_str).unwrap_or("")
}

fn event_id(event: &Value) -> &str {
    event.get("eventId").and_then(Value::as_str).unwrap_or("")
}

fn event_is_rejected(event: &Value) -> bool {
    event.get("outcome").and_then(Value::as_str) == Some("rejected")
}

/// Drops the oldest events past the limit, keeping rejections longest.
pub fn prune(directory: &str, options: &StoreOptions) -> PortResult<()> {
    let events_directory = Path::new(directory).join("events");
    let count = fs::read_dir(&events_directory)
        .map_err(|error| {
            crate::port::offing_error::node_fs_error(
                &error,
                "scandir",
                &path_text(&events_directory),
            )
        })?
        .count();
    if count <= MAX_EVENTS {
        return Ok(());
    }
    let LoadResult { mut stored, .. } = load(directory, options)?;
    stored.sort_by(|left, right| {
        let left_weight = usize::from(event_is_rejected(&left.event));
        let right_weight = usize::from(event_is_rejected(&right.event));
        right_weight
            .cmp(&left_weight)
            .then_with(|| locale_compare(event_at(&right.event), event_at(&left.event)))
    });
    for entry in stored.into_iter().skip(MAX_EVENTS) {
        let _ = fs::remove_file(&entry.file);
    }
    Ok(())
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temporary_name(file: &str) -> String {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{file}.{}-{nanos}-{counter}.tmp", std::process::id())
}

/// Adds one event to an opted-in project. A replayed event ID keeps its first record.
pub fn append_event(root: &str, event: &Value, options: &StoreOptions) -> PortResult<String> {
    let env = options.env_or_process();
    if !is_memory_enabled(root, Some(&env))? {
        return Ok("disabled".to_owned());
    }
    if !is_agent_event(event)
        || event.get("projectId").and_then(Value::as_str) != Some(project_id(root)?.as_str())
    {
        return Ok("invalid".to_owned());
    }
    let directory = memory_directory(root, Some(&env))?;
    let events_directory = Path::new(&directory).join("events");
    let event_id = event_id(event);
    let file = events_directory.join(format!("{}.json", digest(&[event_id])));
    let temporary = PathBuf::from(temporary_name(&path_text(&file)));
    let serialized =
        serde_json::to_string(event).map_err(|error| PortError::plain(error.to_string()))?;
    let content = format!("{serialized}\n");
    let mut write_options = OpenOptions::new();
    write_options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        write_options.mode(0o600);
    }
    let mut file_handle = write_options.open(&temporary).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "open", &path_text(&temporary))
    })?;
    file_handle.write_all(content.as_bytes()).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "write", &path_text(&temporary))
    })?;
    drop(file_handle);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600));
    }
    let link_result = fs::hard_link(&temporary, &file);
    let outcome = match link_result {
        Ok(()) => "added",
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => "duplicate",
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(crate::port::offing_error::node_fs_error(
                &error,
                "link",
                &path_text(&file),
            ));
        }
    };
    let _ = fs::remove_file(&temporary);
    if outcome == "duplicate" {
        return Ok(outcome.to_owned());
    }
    prune(&directory, options)?;
    Ok(outcome.to_owned())
}

pub struct ReadEvents {
    pub events: Vec<Value>,
    pub malformed: usize,
}

/// The read interface for suggestions and session reports: this project's live events, oldest first.
pub fn read_events(root: &str, options: &StoreOptions) -> PortResult<ReadEvents> {
    let env = options.env_or_process();
    let directory = memory_directory(root, Some(&env))?;
    let LoadResult { stored, malformed } = load(&directory, options)?;
    let mut events: Vec<Value> = stored.into_iter().map(|entry| entry.event).collect();
    events.sort_by(|left, right| {
        locale_compare(event_at(left), event_at(right))
            .then_with(|| locale_compare(event_id(left), event_id(right)))
    });
    Ok(ReadEvents { events, malformed })
}

/// Returns the standard schema version for generated event records.
pub fn schema_version() -> &'static str {
    AGENT_EVENT_SCHEMA_VERSION
}

/// Formats a timestamp the way generated events record it.
pub fn timestamp(ms: i64) -> String {
    format_iso_time(ms)
}

/// Reads an event's timestamp in milliseconds, as `Date.parse` does in the baseline.
pub fn parse_time(text: &str) -> Option<i64> {
    parse_js_time_ms(text)
}

/// Convenience for building an environment map in tests.
pub fn env_object(entries: &[(&str, &str)]) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert((*key).to_owned(), Value::String((*value).to_owned()));
    }
    Value::Object(map)
}

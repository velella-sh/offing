//! Port of `src/watch.ts`.

use std::fs;
use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use indexmap::IndexMap;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::port::collation::locale_compare;
use crate::port::engine::detect::EngineDetector;
use crate::port::engine::index::scan_repository_findings;
use crate::port::i18n::t;
use crate::port::offing_error::js_resolve;
use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::treemap::{severity_name, severity_weight};
use crate::types::{Finding, Severity};

const WEEK_MS: f64 = 7.0 * 24.0 * 60.0 * 60.0 * 1000.0;

fn serialize_js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    velella_ebb::validate::js::number(*value).serialize(serializer)
}

fn is_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn environment() -> Value {
    let mut map = Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

fn resolved_env<'a>(options: &'a WatchOptions, fallback: &'a Value) -> &'a Value {
    options.env.as_ref().unwrap_or(fallback)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeverityCounts {
    #[serde(serialize_with = "serialize_js_number")]
    pub info: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub low: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub medium: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub high: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub critical: f64,
}

impl SeverityCounts {
    pub fn empty() -> Self {
        Self {
            info: 0.0,
            low: 0.0,
            medium: 0.0,
            high: 0.0,
            critical: 0.0,
        }
    }

    pub fn get(&self, severity: &Severity) -> f64 {
        match severity {
            Severity::Info => self.info,
            Severity::Low => self.low,
            Severity::Medium => self.medium,
            Severity::High => self.high,
            Severity::Critical => self.critical,
        }
    }

    pub fn add(&mut self, severity: &Severity, value: f64) {
        match severity {
            Severity::Info => self.info += value,
            Severity::Low => self.low += value,
            Severity::Medium => self.medium += value,
            Severity::High => self.high += value,
            Severity::Critical => self.critical += value,
        }
    }
}

/// Per-project risk snapshot stored for board trends between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchProjectSummary {
    #[serde(serialize_with = "serialize_js_number")]
    pub score: f64,
    pub by_severity: SeverityCounts,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_deadline: Option<String>,
}

/// ▲ risk went up, ▼ risk went down, ● unchanged or no prior summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WatchTrend {
    Worse,
    Better,
    Same,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WatchChange {
    pub project: String,
    pub finding: Finding,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchFailure {
    pub project: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDigest {
    pub schema_version: String,
    pub projects: u64,
    pub ran: bool,
    pub changes: Vec<WatchChange>,
    pub failed: Vec<WatchFailure>,
}

#[derive(Clone, Debug, Default)]
pub struct WatchOptions {
    pub env: Option<Value>,
    pub now: Option<DateTime<Utc>>,
    pub weekly: bool,
}

impl WatchOptions {
    pub fn with_env(mut self, env: Value) -> Self {
        self.env = Some(env);
        self
    }

    pub fn with_now(mut self, now: DateTime<Utc>) -> Self {
        self.now = Some(now);
        self
    }

    pub fn weekly(mut self, weekly: bool) -> Self {
        self.weekly = weekly;
        self
    }
}

/// Projects and prior summaries the board needs; digest keys stay out of the board write path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WatchBoardState {
    pub projects: Vec<String>,
    pub summaries: IndexMap<String, WatchProjectSummary>,
}

#[derive(Clone, Debug, PartialEq)]
struct WatchState {
    projects: Vec<String>,
    seen: Vec<String>,
    last_digest: Option<String>,
    summaries: Option<IndexMap<String, WatchProjectSummary>>,
    order: Vec<String>,
}

impl WatchState {
    fn empty() -> Self {
        Self {
            projects: Vec::new(),
            seen: Vec::new(),
            last_digest: None,
            summaries: None,
            order: vec!["projects".into(), "seen".into()],
        }
    }
}

fn join_paths(parts: &[&str]) -> String {
    let rootful = parts
        .iter()
        .find(|part| !part.is_empty())
        .is_some_and(|part| part.starts_with('/') || (cfg!(windows) && part.starts_with('\\')));
    let joined = crate::port::offing_error::js_join(parts);
    let rooted = joined.starts_with('/')
        || (cfg!(windows) && joined.starts_with('\\'))
        || (cfg!(windows) && joined.as_bytes().get(1) == Some(&b':'));
    if rootful && !rooted {
        format!("{}{joined}", std::path::MAIN_SEPARATOR)
    } else {
        joined
    }
}

fn personal_directory_path(env: &Value) -> String {
    let home = env
        .get("HOME")
        .and_then(Value::as_str)
        .or_else(|| env.get("USERPROFILE").and_then(Value::as_str))
        .map(str::to_owned)
        .or_else(|| std::env::var("HOME").ok())
        .or_else(|| std::env::var("USERPROFILE").ok())
        .unwrap_or_default();
    let base = match env.get("XDG_CONFIG_HOME").and_then(Value::as_str) {
        Some(value) => value.to_owned(),
        None => join_paths(&[&home, ".config"]),
    };
    join_paths(&[&base, "offing"])
}

/// ```typescript
/// watchStateFile(env: NodeJS.ProcessEnv = process.env): string
/// ```
pub fn watch_state_file(env: Option<&Value>) -> String {
    let owned = environment();
    let env = env.unwrap_or(&owned);
    join_paths(&[&personal_directory_path(env), "watch.json"])
}

/// ```typescript
/// parseSeverityCounts(raw: unknown): Record<Severity, number> | undefined
/// ```
pub fn parse_severity_counts(raw: &Value) -> Option<SeverityCounts> {
    let object = raw.as_object()?;
    let mut counts = SeverityCounts::empty();
    for severity in [
        Severity::Info,
        Severity::Low,
        Severity::Medium,
        Severity::High,
        Severity::Critical,
    ] {
        let value = object.get(severity_name(&severity))?.as_f64()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        counts.add(&severity, value);
    }
    Some(counts)
}

/// ```typescript
/// parseSummary(raw: unknown): WatchProjectSummary | undefined
/// ```
pub fn parse_summary(raw: &Value) -> Option<WatchProjectSummary> {
    let object = raw.as_object()?;
    let score = object.get("score")?.as_f64()?;
    if !score.is_finite() {
        return None;
    }
    let by_severity = parse_severity_counts(object.get("bySeverity")?)?;
    let next_deadline = match object.get("nextDeadline") {
        None => None,
        Some(Value::String(deadline)) => Some(deadline.clone()),
        Some(_) => return None,
    };
    Some(WatchProjectSummary {
        score,
        by_severity,
        next_deadline,
    })
}

/// ```typescript
/// parseSummaries(raw: unknown): Record<string, WatchProjectSummary> | undefined
/// ```
pub fn parse_summaries(raw: Option<&Value>) -> Option<IndexMap<String, WatchProjectSummary>> {
    let raw = raw?;
    let object = raw.as_object()?;
    let mut summaries = IndexMap::new();
    for (project, value) in object {
        if let Some(summary) = parse_summary(value) {
            summaries.insert(project.clone(), summary);
        }
    }
    Some(summaries)
}

/// ```typescript
/// summarizeFindings(findings: readonly Finding[]): WatchProjectSummary
/// ```
pub fn summarize_findings(findings: &[Finding]) -> WatchProjectSummary {
    let mut by_severity = SeverityCounts::empty();
    for finding in findings {
        by_severity.add(&finding.severity, 1.0);
    }
    let mut score = 0.0;
    for severity in [
        Severity::Info,
        Severity::Low,
        Severity::Medium,
        Severity::High,
        Severity::Critical,
    ] {
        score += by_severity.get(&severity) * severity_weight(&severity);
    }
    let mut deadlines: Vec<String> = findings
        .iter()
        .filter_map(|finding| finding.deadline.clone())
        .collect();
    deadlines.sort_by(|left, right| locale_compare(left, right));
    WatchProjectSummary {
        score,
        by_severity,
        next_deadline: deadlines.into_iter().next(),
    }
}

fn read_error(file: &str, error: &str) -> JsError {
    let values = json!({"file": file, "error": error});
    JsError::error(t(
        "{file} is not readable ({error}); fix or delete it.",
        Some(&values),
    ))
}

fn read_state(env: &Value) -> CoreResult<WatchState> {
    let file = watch_state_file(Some(env));
    let text = match fs::read(&file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WatchState::empty());
        }
        Err(error) => return Err(read_error(&file, &error.to_string())),
    };
    let parsed: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => return Err(read_error(&file, &error.to_string())),
    };
    if parsed.is_null() {
        return Err(read_error(
            &file,
            "Cannot read properties of null (reading 'summaries')",
        ));
    }
    let summaries = parse_summaries(parsed.get("summaries"));
    let projects = parsed
        .get("projects")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let seen = parsed
        .get("seen")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let last_digest = parsed
        .get("lastDigest")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut order = vec!["projects".to_owned(), "seen".to_owned()];
    if last_digest.is_some() {
        order.push("lastDigest".to_owned());
    }
    if summaries.is_some() {
        order.push("summaries".to_owned());
    }
    Ok(WatchState {
        projects,
        seen,
        last_digest,
        summaries,
        order,
    })
}

fn state_value(state: &WatchState, writes: &[&str]) -> Value {
    let mut object = Map::new();
    let put = |object: &mut Map<String, Value>, key: &str| match key {
        "projects" => {
            object.insert(
                key.to_owned(),
                Value::Array(state.projects.iter().cloned().map(Value::String).collect()),
            );
        }
        "seen" => {
            object.insert(
                key.to_owned(),
                Value::Array(state.seen.iter().cloned().map(Value::String).collect()),
            );
        }
        "lastDigest" => {
            if let Some(value) = &state.last_digest {
                object.insert(key.to_owned(), Value::String(value.clone()));
            }
        }
        "summaries" => {
            if let Some(summaries) = &state.summaries
                && let Ok(value) = serde_json::to_value(summaries)
            {
                object.insert(key.to_owned(), value);
            }
        }
        _ => {}
    };
    for key in &state.order {
        put(&mut object, key);
    }
    for key in writes {
        if !object.contains_key(*key) {
            put(&mut object, key);
        }
    }
    Value::Object(object)
}

fn write_state(env: &Value, state: &WatchState, writes: &[&str]) -> CoreResult<()> {
    let file = watch_state_file(Some(env));
    if let Some(parent) = Path::new(&file).parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| JsError::error(error.to_string()))?;
    }
    let mut text = serde_json::to_string_pretty(&state_value(state, writes))
        .map_err(|error| JsError::error(error.to_string()))?;
    text.push('\n');
    fs::write(&file, text).map_err(|error| JsError::error(error.to_string()))
}

/// ```typescript
/// loadWatchBoardState(options: WatchOptions = {}): Promise<WatchBoardState>
/// ```
pub fn load_watch_board_state(options: &WatchOptions) -> CoreResult<WatchBoardState> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    let state = read_state(env)?;
    Ok(WatchBoardState {
        projects: state.projects,
        summaries: state.summaries.unwrap_or_default(),
    })
}

/// ```typescript
/// writeWatchSummaries(summaries: Record<string, WatchProjectSummary>, options: WatchOptions = {}): Promise<void>
/// ```
pub fn write_watch_summaries(
    summaries: &IndexMap<String, WatchProjectSummary>,
    options: &WatchOptions,
) -> CoreResult<()> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    let mut state = read_state(env)?;
    state.summaries = Some(summaries.clone());
    write_state(env, &state, &["summaries"])
}

/// ```typescript
/// listWatched(options: WatchOptions = {}): Promise<string[]>
/// ```
pub fn list_watched(options: &WatchOptions) -> CoreResult<Vec<String>> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    Ok(read_state(env)?.projects)
}

/// ```typescript
/// addWatched(path: string, options: WatchOptions = {}): Promise<boolean>
/// ```
pub fn add_watched(path: &str, options: &WatchOptions) -> CoreResult<bool> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    let mut state = read_state(env)?;
    let project = js_resolve(&[path]);
    if state.projects.contains(&project) {
        return Ok(false);
    }
    state.projects.push(project);
    state
        .projects
        .sort_by(|left, right| locale_compare(left, right));
    write_state(env, &state, &["projects"])?;
    Ok(true)
}

/// ```typescript
/// removeWatched(path: string, options: WatchOptions = {}): Promise<boolean>
/// ```
pub fn remove_watched(path: &str, options: &WatchOptions) -> CoreResult<bool> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    let mut state = read_state(env)?;
    let project = js_resolve(&[path]);
    if !state.projects.contains(&project) {
        return Ok(false);
    }
    let mut summaries = state.summaries.take();
    if let Some(summaries) = summaries.as_mut() {
        summaries.shift_remove(&project);
    }
    let prefix = format!("{project}\n");
    state.projects.retain(|entry| entry != &project);
    state.seen.retain(|key| !key.starts_with(&prefix));
    state.summaries = summaries;
    write_state(env, &state, &["projects", "seen", "summaries"])?;
    Ok(true)
}

/// ```typescript
/// keyOf(project: string, finding: Finding): string
/// ```
pub fn key_of(project: &str, finding: &Finding) -> String {
    format!(
        "{project}\n{}\n{}",
        finding.id,
        finding.deadline.as_deref().unwrap_or("")
    )
}

pub trait ProjectScanner {
    fn scan(&self, project: &str, detectors: &[&dyn EngineDetector]) -> CoreResult<Vec<Finding>>;
}

impl<F> ProjectScanner for F
where
    F: Fn(&str, &[&dyn EngineDetector]) -> CoreResult<Vec<Finding>>,
{
    fn scan(&self, project: &str, detectors: &[&dyn EngineDetector]) -> CoreResult<Vec<Finding>> {
        self(project, detectors)
    }
}

pub struct RepositoryScanner;

impl ProjectScanner for RepositoryScanner {
    fn scan(&self, project: &str, detectors: &[&dyn EngineDetector]) -> CoreResult<Vec<Finding>> {
        scan_repository_findings(project, detectors)
    }
}

fn parse_js_date_ms(text: &str) -> Option<f64> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(text) {
        return Some(parsed.timestamp_millis() as f64);
    }
    if let Ok(parsed) = DateTime::parse_from_rfc3339(&format!("{text}T00:00:00Z")) {
        return Some(parsed.timestamp_millis() as f64);
    }
    None
}

/// ```typescript
/// runWatch(detectors: readonly Detector[], options: WatchOptions & { weekly?: boolean } = {}): Promise<WatchDigest>
/// ```
pub fn run_watch(
    detectors: &[&dyn EngineDetector],
    options: &WatchOptions,
) -> CoreResult<WatchDigest> {
    run_watch_with(&RepositoryScanner, detectors, options)
}

pub fn run_watch_with(
    scanner: &dyn ProjectScanner,
    detectors: &[&dyn EngineDetector],
    options: &WatchOptions,
) -> CoreResult<WatchDigest> {
    let owned = environment();
    let env = resolved_env(options, &owned);
    let state = read_state(env)?;
    let now = options.now.unwrap_or_else(Utc::now);
    if options.weekly
        && let Some(last) = state.last_digest.as_deref()
        && !last.is_empty()
        && let Some(parsed) = parse_js_date_ms(last)
        && (now.timestamp_millis() as f64 - parsed) < WEEK_MS
    {
        return Ok(WatchDigest {
            schema_version: "offing.watch.v1".into(),
            projects: state.projects.len() as u64,
            ran: false,
            changes: Vec::new(),
            failed: Vec::new(),
        });
    }
    let known: std::collections::HashSet<String> = state.seen.iter().cloned().collect();
    let mut changes = Vec::new();
    let mut failed = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut summaries = state.summaries.clone().unwrap_or_default();
    for project in &state.projects {
        match scanner.scan(project, detectors) {
            Ok(findings) => {
                summaries.insert(project.clone(), summarize_findings(&findings));
                for finding in findings {
                    let key = key_of(project, &finding);
                    current.push(key.clone());
                    if !known.contains(&key) {
                        changes.push(WatchChange {
                            project: project.clone(),
                            finding,
                        });
                    }
                }
            }
            Err(error) => {
                failed.push(WatchFailure {
                    project: project.clone(),
                    reason: error.message,
                });
                let prefix = format!("{project}\n");
                current.extend(
                    state
                        .seen
                        .iter()
                        .filter(|key| key.starts_with(&prefix))
                        .cloned(),
                );
            }
        }
    }
    let mut seen = Vec::new();
    let mut seen_set = std::collections::HashSet::new();
    for key in current {
        if seen_set.insert(key.clone()) {
            seen.push(key);
        }
    }
    seen.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let next_state = WatchState {
        projects: state.projects.clone(),
        seen,
        last_digest: Some(now.to_rfc3339_opts(SecondsFormat::Millis, true)),
        summaries: Some(summaries),
        order: state.order.clone(),
    };
    write_state(env, &next_state, &["seen", "lastDigest", "summaries"])?;
    Ok(WatchDigest {
        schema_version: "offing.watch.v1".into(),
        projects: state.projects.len() as u64,
        ran: true,
        changes,
        failed,
    })
}

fn format_change_line(
    project: &str,
    severity: &str,
    title: &str,
    path: &str,
    deadline: Option<&str>,
) -> String {
    let mut values = Map::new();
    values.insert("project".into(), Value::String(project.to_owned()));
    values.insert("severity".into(), Value::String(severity.to_owned()));
    values.insert("title".into(), Value::String(title.to_owned()));
    values.insert("path".into(), Value::String(path.to_owned()));
    let deadline = deadline.filter(|deadline| !deadline.is_empty());
    if let Some(deadline) = deadline {
        values.insert("date".into(), Value::String(deadline.to_owned()));
        t(
            "{project}: [{severity}] {title} (deadline {date}) at {path}",
            Some(&Value::Object(values)),
        )
    } else {
        t(
            "{project}: [{severity}] {title} at {path}",
            Some(&Value::Object(values)),
        )
    }
}

/// ```typescript
/// changeLine({ project, finding }: WatchChange): string
/// ```
pub fn change_line(change: &WatchChange) -> String {
    format_change_line(
        &change.project,
        severity_name(&change.finding.severity),
        &change.finding.title,
        &change.finding.location.path,
        change.finding.deadline.as_deref(),
    )
}

fn change_line_value(change: &Value) -> String {
    let project = js_string(change.get("project"));
    let finding = change.get("finding").unwrap_or(&Value::Null);
    let severity = js_string(finding.get("severity"));
    let title = js_string(finding.get("title"));
    let path = js_string(
        finding
            .get("location")
            .and_then(|location| location.get("path")),
    );
    let deadline = finding
        .get("deadline")
        .and_then(Value::as_str)
        .filter(|deadline| !deadline.is_empty());
    format_change_line(&project, &severity, &title, &path, deadline)
}

/// ```typescript
/// renderWatchText(digest: WatchDigest): string
/// ```
pub fn render_watch_text<D: Serialize + ?Sized>(digest: &D) -> CoreResult<String> {
    let value = serde_json::to_value(digest).map_err(|error| JsError::error(error.to_string()))?;
    if !is_truthy(value.get("ran")) {
        return Ok(t(
            "The last digest is less than a week old; nothing to report yet.",
            None,
        ));
    }
    let projects = value.get("projects").cloned().unwrap_or(Value::Null);
    if projects.as_f64() == Some(0.0) {
        return Ok(t(
            "No projects are watched. Add one with `offing watch add <path>`.",
            None,
        ));
    }
    let changes = value
        .get("changes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let failed = value
        .get("failed")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lines = Vec::new();
    if changes.is_empty() {
        if projects.as_f64() == Some(1.0) {
            lines.push(t("No changes since the last digest (1 project).", None));
        } else {
            let values = json!({"count": projects});
            lines.push(t(
                "No changes since the last digest ({count} projects).",
                Some(&values),
            ));
        }
    } else {
        if changes.len() == 1 {
            lines.push(t("1 new finding since the last digest:", None));
        } else {
            let values = json!({"count": changes.len()});
            lines.push(t(
                "{count} new findings since the last digest:",
                Some(&values),
            ));
        }
        for change in &changes {
            lines.push(format!("- {}", change_line_value(change)));
        }
    }
    for entry in &failed {
        let values = json!({
            "project": js_string(entry.get("project")),
            "reason": js_string(entry.get("reason")),
        });
        lines.push(t("Could not scan {project}: {reason}", Some(&values)));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::node_file_system::NodeFileSystem;
    use crate::port::treemap::severity_weight;
    use crate::types::{Confidence, ScanFileSystem, SourceLocation};
    use serde_json::json;
    use std::cell::RefCell;

    fn temp_env() -> (String, Value) {
        let home = NodeFileSystem
            .make_temporary_directory("offing-watch-test-")
            .unwrap();
        let env = json!({
            "HOME": home,
            "USERPROFILE": home,
            "XDG_CONFIG_HOME": format!("{home}/.config"),
        });
        (home, env)
    }

    fn finding(id: &str, severity: Severity, deadline: Option<&str>) -> Finding {
        Finding {
            id: id.into(),
            rule_id: "rule".into(),
            detector: "fake".into(),
            title: format!("Finding {id}"),
            summary: String::new(),
            severity,
            confidence: Confidence::Exact,
            location: SourceLocation {
                path: "package.json".into(),
                line: None,
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: None,
            requires: None,
            deadline: deadline.map(str::to_owned),
            support: None,
            sources: Vec::new(),
            advisory_ids: None,
            usages: None,
            impact: None,
            migration: None,
            effort: None,
            packages: None,
            affected_packages: None,
        }
    }

    #[test]
    fn state_file_uses_personal_directory() {
        let home_env = json!({"HOME": "/home/test"});
        let (expected_home, expected_xdg) = if cfg!(windows) {
            (
                r"\home\test\.config\offing\watch.json",
                r"\tmp\xdg\offing\watch.json",
            )
        } else {
            (
                "/home/test/.config/offing/watch.json",
                "/tmp/xdg/offing/watch.json",
            )
        };
        assert_eq!(watch_state_file(Some(&home_env)), expected_home);
        let xdg_env = json!({"HOME": "/home/test", "XDG_CONFIG_HOME": "/tmp/xdg"});
        assert_eq!(watch_state_file(Some(&xdg_env)), expected_xdg);
    }

    #[test]
    fn parses_and_summarizes_findings_and_state_values() {
        let summary = summarize_findings(&[
            finding("a", Severity::Critical, Some("2027-03-01")),
            finding("b", Severity::High, Some("2026-01-02")),
            finding("c", Severity::High, None),
            finding("d", Severity::Info, Some("2027-02-01")),
        ]);
        assert_eq!(summary.score, 8.0 + 4.0 + 4.0 + 0.5);
        assert_eq!(summary.by_severity.critical, 1.0);
        assert_eq!(summary.by_severity.high, 2.0);
        assert_eq!(summary.next_deadline.as_deref(), Some("2026-01-02"));
        let value = serde_json::to_value(&summary).unwrap();
        assert_eq!(
            value,
            json!({
                "score": 16.5,
                "bySeverity": {"info": 1, "low": 0, "medium": 0, "high": 2, "critical": 1},
                "nextDeadline": "2026-01-02"
            })
        );
        assert!(parse_summary(&value).is_some());
        assert!(parse_summary(&json!({"score": 1, "bySeverity": {"info": 0}})).is_none());
        assert!(parse_summary(&json!({"score": "x", "bySeverity": value["bySeverity"]})).is_none());
        let parsed = parse_summaries(Some(&json!({"/a": value}))).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parse_summaries(None), None);
        assert_eq!(parse_summaries(Some(&json!([]))), None);
    }

    #[test]
    fn registers_lists_and_removes_projects_once() {
        let (home, env) = temp_env();
        let options = WatchOptions::default().with_env(env);
        let a = Path::new(&home).join("a").to_string_lossy().into_owned();
        let b = Path::new(&home).join("b").to_string_lossy().into_owned();
        assert!(add_watched(&b, &options).unwrap());
        assert!(add_watched(&a, &options).unwrap());
        assert!(!add_watched(&a, &options).unwrap());
        let mut listed = list_watched(&options).unwrap();
        listed.sort();
        assert_eq!(listed.len(), 2);
        assert!(remove_watched(&a, &options).unwrap());
        assert!(!remove_watched(&a, &options).unwrap());
        assert_eq!(list_watched(&options).unwrap(), vec![b]);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn new_deadline_appears_once_and_failures_keep_history() {
        let (home, env) = temp_env();
        let options = WatchOptions::default().with_env(env);
        add_watched(&home, &options).unwrap();
        let findings = RefCell::new(vec![finding("a", Severity::High, None)]);
        let scanner =
            |_project: &str, _detectors: &[&dyn EngineDetector]| Ok(findings.borrow().clone());
        let first = run_watch_with(&scanner, &[], &options).unwrap();
        assert_eq!(first.projects, 1);
        assert!(first.ran);
        assert_eq!(first.changes.len(), 1);
        assert_eq!(
            run_watch_with(&scanner, &[], &options)
                .unwrap()
                .changes
                .len(),
            0
        );

        findings.replace(vec![
            finding("a", Severity::High, Some("2027-03-01")),
            finding("b", Severity::High, None),
        ]);
        let third = run_watch_with(&scanner, &[], &options).unwrap();
        assert_eq!(third.changes.len(), 2);
        let text = render_watch_text(&third).unwrap();
        assert!(text.contains("deadline 2027-03-01"));
        assert_eq!(
            run_watch_with(&scanner, &[], &options)
                .unwrap()
                .changes
                .len(),
            0
        );

        let broken =
            |_project: &str, _detectors: &[&dyn EngineDetector]| Err(JsError::error("boom"));
        let failed = run_watch_with(&broken, &[], &options).unwrap();
        assert_eq!(failed.failed.len(), 1);
        assert!(
            render_watch_text(&failed)
                .unwrap()
                .contains("Could not scan")
        );
        assert_eq!(
            run_watch_with(&scanner, &[], &options)
                .unwrap()
                .changes
                .len(),
            0
        );
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn weekly_waits_a_week_between_digests() {
        let (home, env) = temp_env();
        let start = DateTime::parse_from_rfc3339("2027-01-15T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let scanner = |_project: &str, _detectors: &[&dyn EngineDetector]| Ok(Vec::new());
        add_watched(&home, &(WatchOptions::default().with_env(env.clone()))).unwrap();
        let first = WatchOptions::default()
            .with_env(env.clone())
            .with_now(start)
            .weekly(true);
        assert!(run_watch_with(&scanner, &[], &first).unwrap().ran);
        let second = WatchOptions::default()
            .with_env(env.clone())
            .with_now(
                DateTime::parse_from_rfc3339("2027-01-20T00:00:00Z")
                    .unwrap()
                    .with_timezone(&Utc),
            )
            .weekly(true);
        let skipped = run_watch_with(&scanner, &[], &second).unwrap();
        assert!(!skipped.ran);
        assert_eq!(
            render_watch_text(&skipped).unwrap(),
            "The last digest is less than a week old; nothing to report yet."
        );
        let third = WatchOptions::default()
            .with_env(env)
            .with_now(
                DateTime::parse_from_rfc3339("2027-01-22T00:00:01Z")
                    .unwrap()
                    .with_timezone(&Utc),
            )
            .weekly(true);
        assert!(run_watch_with(&scanner, &[], &third).unwrap().ran);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn renders_digest_text_variants() {
        let no_projects = json!({
            "schemaVersion": "offing.watch.v1",
            "projects": 0,
            "ran": true,
            "changes": [],
            "failed": []
        });
        assert_eq!(
            render_watch_text(&no_projects).unwrap(),
            "No projects are watched. Add one with `offing watch add <path>`."
        );
        let no_changes = json!({
            "schemaVersion": "offing.watch.v1",
            "projects": 3,
            "ran": true,
            "changes": [],
            "failed": []
        });
        assert_eq!(
            render_watch_text(&no_changes).unwrap(),
            "No changes since the last digest (3 projects)."
        );
        let one = json!({
            "schemaVersion": "offing.watch.v1",
            "projects": 1,
            "ran": true,
            "changes": [{
                "project": "/repo",
                "finding": {
                    "id": "a", "ruleId": "r", "detector": "d", "title": "Old runtime",
                    "summary": "s", "severity": "high", "confidence": "exact",
                    "location": {"path": "package.json", "line": 3}, "sources": [],
                    "deadline": "2027-03-01"
                }
            }],
            "failed": [{"project": "/c", "reason": "boom"}]
        });
        let text = render_watch_text(&one).unwrap();
        assert_eq!(
            text,
            "1 new finding since the last digest:\n- /repo: [high] Old runtime (deadline 2027-03-01) at package.json\nCould not scan /c: boom"
        );
        let digest: WatchDigest = serde_json::from_value(one).unwrap();
        assert_eq!(render_watch_text(&digest).unwrap(), text);
        let _ = severity_weight(&Severity::High);
    }

    #[test]
    fn preserves_existing_state_key_order_when_adding_digest_fields() {
        let (home, env) = temp_env();
        let file = watch_state_file(Some(&env));
        fs::create_dir_all(Path::new(&file).parent().unwrap()).unwrap();
        fs::write(&file, "{\"projects\":[],\"seen\":[],\"summaries\":{}}").unwrap();
        let scanner = |_project: &str, _detectors: &[&dyn EngineDetector]| Ok(Vec::new());
        let options = WatchOptions::default().with_env(env.clone());
        run_watch_with(&scanner, &[], &options).unwrap();
        let parsed: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<String> = parsed.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, vec!["projects", "seen", "summaries", "lastDigest"]);
        run_watch_with(&scanner, &[], &options).unwrap();
        let parsed: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<String> = parsed.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, vec!["projects", "seen", "lastDigest", "summaries"]);
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn normalizes_existing_state_fields_and_drops_unknown_entries() {
        let (home, env) = temp_env();
        let file = watch_state_file(Some(&env));
        fs::create_dir_all(Path::new(&file).parent().unwrap()).unwrap();
        fs::write(&file, "{\"summaries\":{}}").unwrap();
        let options = WatchOptions::default().with_env(env.clone());
        write_watch_summaries(&IndexMap::new(), &options).unwrap();
        let parsed: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<String> = parsed.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, vec!["projects", "seen", "summaries"]);
        fs::write(
            &file,
            "{\"seen\":[\"x\"],\"projects\":[],\"extra\":1,\"summaries\":{}}",
        )
        .unwrap();
        let project = home.clone();
        assert!(add_watched(&project, &options).unwrap());
        let parsed: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<String> = parsed.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, vec!["projects", "seen", "summaries"]);
        assert_eq!(parsed.get("extra"), None);
        let _ = fs::remove_dir_all(&home);
    }
}

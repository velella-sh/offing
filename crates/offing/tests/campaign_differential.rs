use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use offing::differential::{Outcome, replay};
use offing::port::action_tracking_issue;
use offing::port::campaign::forge;
use offing::port::campaign::host_config::{self, HostPermissions, HostTarget};
use offing::port::campaign::host_http::{
    CampaignHttp, CampaignTransport, HostHttpOptions, NowFn, RequestOptions,
};
use offing::port::campaign::run as campaign_run;
use offing::port::fleet::http::{HttpResponse, WaitFn};
use offing::port::fleet::remote::parse_url;
use offing::port::fleet_forecast::model::repository_key;
use offing::port::policy_replay::cache::{ReplayScanCache, replay_scan_key};
use offing::port::policy_replay::contracts::ReplaySample;
use offing::port::policy_replay::history::remote_history_from_changes;
use offing::port::policy_replay::remote::remote_selection;
use offing::port::policy_replay::report::{
    compare_saved_replay, make_replay_report, render_replay_markdown,
};
use offing::port::policy_replay::run::{ReplayOutcome, ReplayRunOptions, Scanned, run_replay};
use offing::port::required::{CoreResult, JsError};
use offing::port::treemap;
use offing::port::watch;
use offing::port::watch_board::{self, BoardEntry, BoardOptions};
use offing::types::{Confidence, Finding, Severity, SourceLocation};
use serde::Serialize;
use serde_json::{Map, Value, json};

const RECORDING: &str = include_str!("../../../rust/module-cases/campaign.json");

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "offing-campaign-diff-{prefix}-{}-{id}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(float) = number.as_f64()
                && number.is_f64()
                && float.is_finite()
                && float.fract() == 0.0
                && float.abs() <= 9_007_199_254_740_992.0
            {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value_outcome(value: Value) -> Result<Outcome, String> {
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn serialize_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    value_outcome(serde_json::to_value(value).map_err(|error| error.to_string())?)
}

fn error_outcome(error: JsError) -> Result<Outcome, String> {
    Ok(Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    })
}

fn error_json(error: &JsError) -> Value {
    let mut object = Map::new();
    object.insert("name".into(), Value::String(error.name.clone()));
    object.insert("message".into(), Value::String(error.message.clone()));
    if let Some(code) = &error.code {
        object.insert("code".into(), Value::String(code.clone()));
    }
    Value::Object(object)
}

fn string<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn number(input: &Value, key: &str) -> Option<f64> {
    input.get(key).and_then(Value::as_f64)
}

fn array<'a>(input: &'a Value, key: &str) -> &'a [Value] {
    input
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn string_list(input: &Value, key: &str) -> Vec<String> {
    array(input, key)
        .iter()
        .filter_map(|item| item.as_str().map(str::to_owned))
        .collect()
}

fn parse_severity(value: Option<&Value>) -> CoreResult<Severity> {
    match value.and_then(Value::as_str) {
        Some("info") => Ok(Severity::Info),
        Some("low") => Ok(Severity::Low),
        Some("medium") => Ok(Severity::Medium),
        Some("high") => Ok(Severity::High),
        Some("critical") => Ok(Severity::Critical),
        _ => Err(JsError::type_error("invalid severity")),
    }
}

fn finding_from_value(value: &Value) -> CoreResult<Finding> {
    let location = value.get("location").unwrap_or(&Value::Null);
    let line = location.get("line").and_then(Value::as_f64);
    Ok(Finding {
        id: string(value, "id").unwrap_or("").to_owned(),
        rule_id: value
            .get("ruleId")
            .and_then(Value::as_str)
            .unwrap_or("rule")
            .to_owned(),
        detector: value
            .get("detector")
            .and_then(Value::as_str)
            .unwrap_or("d")
            .to_owned(),
        title: value
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(string(value, "id").unwrap_or(""))
            .to_owned(),
        summary: value
            .get("summary")
            .and_then(Value::as_str)
            .unwrap_or("s")
            .to_owned(),
        severity: parse_severity(value.get("severity"))?,
        confidence: Confidence::Exact,
        location: SourceLocation {
            path: location
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or("package.json")
                .to_owned(),
            line,
            column: location.get("column").and_then(Value::as_f64),
            json_pointer: location
                .get("jsonPointer")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
        dependency_path: None,
        replacement: value
            .get("replacement")
            .and_then(Value::as_str)
            .map(str::to_owned),
        requires: None,
        deadline: value
            .get("deadline")
            .and_then(Value::as_str)
            .map(str::to_owned),
        support: None,
        sources: Vec::new(),
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: None,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn findings_from_values(values: &[Value]) -> CoreResult<Vec<Finding>> {
    values.iter().map(finding_from_value).collect()
}

fn response_from_spec(spec: &Value) -> Result<HttpResponse, String> {
    if spec.get("networkError").and_then(Value::as_bool) == Some(true) {
        return Err("network down".into());
    }
    let status = spec.get("status").and_then(Value::as_f64).unwrap_or(200.0) as u16;
    let payload = if let Some(repeat) = spec.get("repeat").and_then(Value::as_u64) {
        Value::String("x".repeat(repeat as usize))
    } else {
        spec.get("body").cloned().unwrap_or(Value::Null)
    };
    let body = match payload {
        Value::Null => String::new(),
        Value::String(text) => text,
        other => serde_json::to_string(&other).map_err(|error| error.to_string())?,
    };
    let mut response = HttpResponse::new(status).body(body.into_bytes());
    if let Some(headers) = spec.get("headers").and_then(Value::as_object) {
        for (name, value) in headers {
            if let Some(value) = value.as_str() {
                response = response.header(name, value);
            }
        }
    }
    Ok(response)
}

type ScriptedHttp = (
    HostHttpOptions,
    Arc<Mutex<Vec<Value>>>,
    Arc<Mutex<Vec<Value>>>,
);

fn scripted_http(responses: &[Value], now_value: f64) -> ScriptedHttp {
    let responses: Arc<Vec<Value>> = Arc::new(responses.to_vec());
    let calls = Arc::new(Mutex::new(Vec::new()));
    let waits = Arc::new(Mutex::new(Vec::new()));
    let index = Arc::new(AtomicUsize::new(0));
    let calls_clone = Arc::clone(&calls);
    let responses_clone = Arc::clone(&responses);
    let request: Arc<CampaignTransport> = Arc::new(move |url, request| {
        let mut headers = Map::new();
        for (name, value) in &request.headers {
            headers.insert(name.clone(), Value::String(value.clone()));
        }
        let body = match &request.body {
            Some(body) => Value::String(body.clone()),
            None => Value::Null,
        };
        calls_clone.lock().unwrap().push(json!({
            "url": url,
            "method": request.method,
            "headers": headers,
            "body": body,
            "redirect": "error",
        }));
        let current = index.fetch_add(1, Ordering::SeqCst);
        let spec = responses_clone
            .get(current)
            .cloned()
            .unwrap_or_else(|| json!({"status": 500, "body": {"message": "no script"}}));
        response_from_spec(&spec)
    });
    let waits_clone = Arc::clone(&waits);
    let wait: Arc<WaitFn> = Arc::new(move |millis| {
        waits_clone.lock().unwrap().push(json!(millis));
    });
    let now: Arc<NowFn> = Arc::new(move || now_value);
    (
        HostHttpOptions {
            request: Some(request),
            wait: Some(wait),
            now: Some(now),
        },
        calls,
        waits,
    )
}

fn host_target(input: &Value) -> Result<HostTarget, String> {
    let origin = parse_url(string(input, "origin")?).ok_or_else(|| "invalid origin".to_owned())?;
    Ok(HostTarget {
        repo: string(input, "repo")?.to_owned(),
        base_branch: string(input, "baseBranch")?.to_owned(),
        gitlab: input
            .get("gitlab")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        origin,
        token: string(input, "token")?.to_owned(),
        actor_id: number(input, "actorId").unwrap_or(0.0),
    })
}

fn permissions_from_json(value: &Value) -> CoreResult<HostPermissions> {
    let directory = TempDir::new("permissions");
    let file = directory.join("permissions.json");
    std::fs::write(&file, serde_json::to_string(value).unwrap()).unwrap();
    host_config::read_host_permissions(&file.to_string_lossy())
}

fn host_permissions_value(value: &HostPermissions) -> Value {
    let repositories: Vec<Value> = value
        .repositories
        .iter()
        .map(|permission| {
            json!({
                "host": permission.host,
                "name": permission.name,
                "baseBranch": permission.base_branch,
                "tokenEnv": permission.token_env,
                "actorId": permission.actor_id,
            })
        })
        .collect();
    json!({
        "campaign": value.campaign,
        "repositories": repositories,
    })
}

fn operations_value(value: &host_config::OperationsPermission) -> Value {
    json!({
        "campaign": value.campaign,
        "repository": value.repository,
        "tokenEnv": value.token_env,
        "actorId": value.actor_id,
    })
}

struct Execution {
    executed: Arc<Mutex<Vec<String>>>,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    outcomes: Value,
    checkpoint: Option<String>,
}

impl campaign_run::CampaignExecution for Execution {
    fn execute(
        &self,
        repository: &mut Value,
        checkpoint: &campaign_run::Checkpoint<'_>,
    ) -> CoreResult<campaign_run::CampaignResult> {
        let name = repository
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        let mut peak = self.peak.load(Ordering::SeqCst);
        while active > peak {
            match self
                .peak
                .compare_exchange(peak, active, Ordering::SeqCst, Ordering::SeqCst)
            {
                Ok(_) => break,
                Err(value) => peak = value,
            }
        }
        self.executed.lock().unwrap().push(name.clone());
        if let Some(checkpoint_id) = &self.checkpoint {
            thread::sleep(Duration::from_millis(20));
            checkpoint(repository, checkpoint_id)?;
        }
        self.active.fetch_sub(1, Ordering::SeqCst);
        let outcome = self
            .outcomes
            .get(&name)
            .cloned()
            .unwrap_or_else(|| json!({"status": "verified"}));
        if outcome.get("status").and_then(Value::as_str) == Some("failed") {
            Ok(campaign_run::CampaignResult::Failed {
                reason: outcome
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("failed")
                    .to_owned(),
            })
        } else {
            Ok(campaign_run::CampaignResult::Verified)
        }
    }
}

struct MemoryCache {
    entries: Arc<Mutex<HashMap<String, Value>>>,
}

impl ReplayScanCache<Value> for MemoryCache {
    fn get(&self, key: &str) -> Option<Value> {
        self.entries.lock().unwrap().get(key).cloned()
    }

    fn set(&self, key: &str, value: &Value) {
        self.entries
            .lock()
            .unwrap()
            .insert(key.to_owned(), value.clone());
    }
}

fn run_op(input: &Value) -> Result<Outcome, String> {
    match string(input, "op")? {
        "treemap" => {
            let layout = treemap::layout_treemap_value(
                array(input, "findings"),
                input.get("options").filter(|value| !value.is_null()),
            )
            .map_err(|error| error.message)?;
            serialize_outcome(layout)
        }
        "treemapSvg" => {
            let svg = treemap::render_treemap_svg_value(
                array(input, "findings"),
                input.get("options").filter(|value| !value.is_null()),
            )
            .map_err(|error| error.message)?;
            value_outcome(Value::String(svg))
        }
        "treemapId" => value_outcome(Value::String(treemap::treemap_file_id(string(
            input, "path",
        )?))),
        "treemapConstants" => value_outcome(treemap::treemap_constants()),
        "watchSummarize" => {
            let findings =
                findings_from_values(array(input, "findings")).map_err(|error| error.message)?;
            serialize_outcome(watch::summarize_findings(&findings))
        }
        "watchRender" => {
            let digest = input
                .get("digest")
                .ok_or_else(|| "missing digest".to_owned())?;
            let text = watch::render_watch_text(digest).map_err(|error| error.message)?;
            value_outcome(Value::String(text))
        }
        "watchStateFile" => {
            let mut env = Map::new();
            env.insert(
                "HOME".into(),
                Value::String(
                    input
                        .get("home")
                        .and_then(Value::as_str)
                        .unwrap_or("/home/test")
                        .to_owned(),
                ),
            );
            if let Some(xdg) = input.get("xdg").and_then(Value::as_str) {
                env.insert("XDG_CONFIG_HOME".into(), Value::String(xdg.to_owned()));
            }
            let env = Value::Object(env);
            let mut file = watch::watch_state_file(Some(&env));
            if cfg!(windows) {
                // The recorded oracle vectors were captured on POSIX; compare native layout with
                // normalized separators here. Native Windows paths are asserted in watch.rs.
                file = file.replace('\\', "/");
            }
            value_outcome(Value::String(file))
        }
        "watchBoardTrend" => {
            let trend = watch_board::trend_against(
                number(input, "current").unwrap_or(0.0),
                number(input, "previous"),
            );
            serialize_outcome(trend)
        }
        "watchBoardCompare" => {
            let parse_entry = |value: &Value| -> Result<BoardEntry, String> {
                let project = string(value, "project")?.to_owned();
                let summary = watch::parse_summary(
                    value
                        .get("summary")
                        .ok_or_else(|| "missing summary".to_owned())?,
                )
                .ok_or_else(|| "invalid summary".to_owned())?;
                Ok(BoardEntry { project, summary })
            };
            let left = parse_entry(input.get("left").ok_or_else(|| "missing left".to_owned())?)?;
            let right = parse_entry(
                input
                    .get("right")
                    .ok_or_else(|| "missing right".to_owned())?,
            )?;
            let ordering = watch_board::compare_board_summaries(&left, &right);
            let value = match ordering {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            value_outcome(json!(value))
        }
        "watchBoardBars" => {
            let counts = input
                .get("bySeverity")
                .and_then(watch::parse_severity_counts)
                .ok_or_else(|| "invalid severity counts".to_owned())?;
            let color = input
                .get("options")
                .and_then(|options| options.get("color"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            value_outcome(Value::String(watch_board::severity_bars(&counts, color)))
        }
        "watchBoardRank" => {
            let mut scanned = Vec::new();
            for entry in array(input, "scanned") {
                let project = string(entry, "project")?.to_owned();
                let summary = watch::parse_summary(
                    entry
                        .get("summary")
                        .ok_or_else(|| "missing summary".to_owned())?,
                )
                .ok_or_else(|| "invalid summary".to_owned())?;
                scanned.push(BoardEntry { project, summary });
            }
            let previous = watch::parse_summaries(input.get("previous")).unwrap_or_default();
            let rows = watch_board::rank_watch_board(&scanned, &previous);
            serialize_outcome(rows)
        }
        "watchBoardRender" => {
            let board = input
                .get("board")
                .ok_or_else(|| "missing board".to_owned())?;
            let options = BoardOptions::from_value(input.get("options"));
            let text = watch_board::render_watch_board_text(board, Some(&options))
                .map_err(|error| error.message)?;
            value_outcome(Value::String(text))
        }
        "trackingRender" => {
            let findings =
                findings_from_values(array(input, "findings")).map_err(|error| error.message)?;
            let previous = input.get("previous").filter(|value| !value.is_null());
            let options = action_tracking_issue::TrackingIssueOptions::from_value(
                input.get("options").unwrap_or(&Value::Null),
            );
            let body = action_tracking_issue::render_tracking_issue(&findings, previous, &options)
                .map_err(|error| error.message)?;
            value_outcome(Value::String(body))
        }
        "trackingSnapshot" => {
            let Some(body) = input.get("body").and_then(Value::as_str) else {
                return Ok(Outcome::Undefined);
            };
            match action_tracking_issue::read_tracking_snapshot(body) {
                Some(value) => value_outcome(value),
                None => Ok(Outcome::Undefined),
            }
        }
        "trackingEventAllowed" => value_outcome(Value::Bool(
            action_tracking_issue::tracking_issue_event_allowed(
                input.get("event").and_then(Value::as_str),
            ),
        )),
        "trackingConstants" => value_outcome(json!({
            "marker": action_tracking_issue::TRACKING_ISSUE_MARKER,
            "title": action_tracking_issue::TRACKING_ISSUE_TITLE,
            "limit": action_tracking_issue::TRACKING_ISSUE_BODY_LIMIT,
        })),
        "policyCacheKey" => {
            let key = replay_scan_key(
                input.get("revisions").unwrap_or(&Value::Null),
                input.get("provenance").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?;
            value_outcome(Value::String(key))
        }
        "policyRemoteSelection" => {
            let selection = remote_selection(
                string(input, "input")?,
                number(input, "last").unwrap_or(0.0),
            );
            match selection {
                Ok(value) => value_outcome(value),
                Err(error) => error_outcome(error),
            }
        }
        "policyRemoteHistory" => {
            let selection = input
                .get("selection")
                .ok_or_else(|| "missing selection".to_owned())?;
            let samples = remote_history_from_changes(selection, array(input, "changes"));
            match samples {
                Ok(samples) => serialize_outcome(samples),
                Err(error) => error_outcome(error),
            }
        }
        "policyReport" => {
            let provenance = input
                .get("provenance")
                .ok_or_else(|| "missing provenance".to_owned())?;
            let policies = array(input, "policies");
            let run = input.get("run").ok_or_else(|| "missing run".to_owned())?;
            match make_replay_report(provenance, policies, run) {
                Ok(value) => value_outcome(value),
                Err(error) => error_outcome(error),
            }
        }
        "policyMarkdown" => {
            let report = input
                .get("report")
                .ok_or_else(|| "missing report".to_owned())?;
            match render_replay_markdown(report) {
                Ok(text) => value_outcome(Value::String(text)),
                Err(error) => error_outcome(error),
            }
        }
        "policyCompare" => {
            let current = input
                .get("current")
                .ok_or_else(|| "missing current".to_owned())?;
            let saved = string(input, "saved")?;
            let directory = TempDir::new("compare");
            let file = directory.join("saved.json");
            std::fs::write(&file, saved).unwrap();
            match compare_saved_replay(current, &file.to_string_lossy()) {
                Ok(value) => value_outcome(value),
                Err(error) => error_outcome(error),
            }
        }
        "policyRun" => {
            let samples: Vec<ReplaySample> =
                serde_json::from_value(input.get("samples").cloned().unwrap_or_else(|| json!([])))
                    .map_err(|error| error.to_string())?;
            let provenance = input.get("provenance").cloned().unwrap_or(Value::Null);
            let policies = array(input, "policies").to_vec();
            let budget_ms = number(input, "budgetMs").unwrap_or(10_000.0);
            let concurrency = number(input, "concurrency").unwrap_or(2.0);
            let entries = Arc::new(Mutex::new(HashMap::new()));
            if let Some(cache) = input.get("cache").and_then(Value::as_object) {
                for (key, value) in cache {
                    entries.lock().unwrap().insert(key.clone(), value.clone());
                }
            }
            let cache = MemoryCache {
                entries: Arc::clone(&entries),
            };
            let scans = input
                .get("scans")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let evaluate_throws = input
                .get("evaluateThrows")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let scan_calls = Arc::new(Mutex::new(Vec::new()));
            let scan_calls_clone = Arc::clone(&scan_calls);
            let scan =
                move |revisions: &offing::port::policy_replay::contracts::ReplayRevisions,
                      _provenance: &Value,
                      signal: &offing::port::policy_replay::run::ReplaySignal|
                      -> CoreResult<Scanned<Value>> {
                    scan_calls_clone
                        .lock()
                        .unwrap()
                        .push(json!([revisions.base, revisions.head]));
                    let key = format!("{}..{}", revisions.base, revisions.head);
                    match scans.get(&key) {
                        Some(Value::String(text)) if text == "throw" => {
                            Err(JsError::error("scan failed"))
                        }
                        Some(Value::String(text)) if text == "wait" => {
                            while !signal.is_aborted() {
                                std::thread::sleep(std::time::Duration::from_millis(1));
                            }
                            Ok(Scanned::Scanned(json!({"waited": key})))
                        }
                        Some(Value::Object(object)) => {
                            match object.get("kind").and_then(Value::as_str) {
                                Some("scanned") => Ok(Scanned::Scanned(
                                    object.get("value").cloned().unwrap_or(Value::Null),
                                )),
                                Some("no-data") => Ok(Scanned::NoData(
                                    object
                                        .get("reason")
                                        .and_then(Value::as_str)
                                        .unwrap_or("missing")
                                        .to_owned(),
                                )),
                                Some("unsupported") => Ok(Scanned::Unsupported(
                                    object
                                        .get("reason")
                                        .and_then(Value::as_str)
                                        .unwrap_or("unsupported")
                                        .to_owned(),
                                )),
                                Some("error") => Ok(Scanned::Error(
                                    object
                                        .get("reason")
                                        .and_then(Value::as_str)
                                        .unwrap_or("error")
                                        .to_owned(),
                                )),
                                _ => Ok(Scanned::NoData("missing".into())),
                            }
                        }
                        _ => Ok(Scanned::NoData("missing".into())),
                    }
                };

            let evaluate =
                move |scan: &Value,
                      policy: &Value,
                      _provenance: &Value,
                      revisions: &offing::port::policy_replay::contracts::ReplayRevisions|
                      -> CoreResult<Value> {
                    let policy_id = policy.get("id").and_then(Value::as_str).unwrap_or("");
                    if evaluate_throws
                        .get(policy_id)
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    {
                        return Err(JsError::error("evaluate failed"));
                    }
                    Ok(json!({
                        "policy": policy_id,
                        "value": scan.get("score").cloned().unwrap_or(json!(0)),
                        "head": revisions.head,
                    }))
                };
            let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = Arc::new(cache);
            let options = ReplayRunOptions::new(
                provenance,
                policies,
                budget_ms,
                concurrency,
                cache_ref,
                Arc::new(scan),
                Arc::new(evaluate),
            );
            match run_replay(&samples, &options) {
                Ok(run) => {
                    let outcomes: Vec<Value> = run
                        .outcomes
                        .iter()
                        .map(|outcome| match outcome {
                            ReplayOutcome::Evaluated { .. } => {
                                serde_json::to_value(outcome).unwrap()
                            }
                            other => serde_json::to_value(other).unwrap(),
                        })
                        .collect();
                    let mut scan_calls = scan_calls.lock().unwrap().clone();
                    scan_calls.sort_by(|left, right| {
                        let left = left.to_string();
                        let right = right.to_string();
                        left.cmp(&right)
                    });
                    value_outcome(json!({
                        "outcomes": outcomes,
                        "stopReason": run.stop_reason.as_str(),
                        "timing": {
                            "scanned": run.timing.scanned,
                            "cacheHits": run.timing.cache_hits,
                        },
                        "scanCalls": scan_calls,
                        "cacheSize": entries.lock().unwrap().len(),
                    }))
                }
                Err(error) => error_outcome(error),
            }
        }
        "budget" => {
            let budget = input.get("budget").cloned().unwrap_or(Value::Null);
            let clock = Arc::new(Mutex::new(number(input, "start").unwrap_or(1000.0)));
            let clock_clone = Arc::clone(&clock);
            let now = move || *clock_clone.lock().unwrap();
            let budget = offing::port::autopilot::limits::budget::create_budget(
                &budget,
                now,
                number(input, "started").or(Some(1000.0)),
                input.get("used").map(|value| {
                    offing::port::autopilot::limits::budget::BudgetUsage::from_value(Some(value))
                }),
            );
            let mut steps = Vec::new();
            for step in array(input, "steps") {
                if let Some(at) = step.get("at").and_then(Value::as_f64) {
                    *clock.lock().unwrap() = at;
                }
                let op = step.get("op").and_then(Value::as_str).unwrap_or("");
                if op == "begin" {
                    match budget.begin() {
                        offing::port::autopilot::limits::budget::Admission::Stop(stop) => {
                            steps.push(json!({"op": "begin", "stop": stop}));
                        }
                        offing::port::autopilot::limits::budget::Admission::Active(admission) => {
                            let mut entry = Map::new();
                            entry.insert("op".into(), json!("begin"));
                            entry.insert("limits".into(), admission.limits().to_value());
                            let checks: Vec<Value> = array(step, "checks")
                                .iter()
                                .map(|usage| {
                                    let usage = offing::port::autopilot::limits::budget::BudgetUsage::from_value(Some(usage));
                                    match admission.check(&usage) {
                                        Some(stop) => Value::String(stop),
                                        None => Value::Null,
                                    }
                                })
                                .collect();
                            entry.insert("checks".into(), Value::Array(checks));
                            let finishes: Vec<Value> = array(step, "finishes")
                                .iter()
                                .map(|usage| {
                                    let usage = offing::port::autopilot::limits::budget::BudgetUsage::from_value(Some(usage));
                                    match admission.finish(&usage) {
                                        Some(stop) => Value::String(stop),
                                        None => Value::Null,
                                    }
                                })
                                .collect();
                            entry.insert("finishes".into(), Value::Array(finishes));
                            steps.push(Value::Object(entry));
                        }
                    }
                } else if op == "clock" {
                    // already applied above
                }
            }
            value_outcome(json!({"steps": steps}))
        }
        "hostTokenNames" => {
            let env = input.get("env").cloned().unwrap_or(Value::Null);
            value_outcome(json!(host_config::campaign_token_names(&env)))
        }
        "hostCredential" => {
            let env = input.get("env").cloned().unwrap_or(Value::Null);
            match host_config::campaign_credential(&env, string(input, "name")?) {
                Ok(token) => value_outcome(Value::String(token)),
                Err(error) => error_outcome(error),
            }
        }
        "hostPermissions" | "operationsPermission" => {
            let directory = TempDir::new("permissions");
            let file = directory.join("permissions.json");
            if let Some(raw) = input.get("raw").and_then(Value::as_str) {
                std::fs::write(&file, raw).unwrap();
            } else if let Some(value) = input.get("value") {
                std::fs::write(&file, serde_json::to_string(value).unwrap()).unwrap();
            }
            if string(input, "op")? == "hostPermissions" {
                match host_config::read_host_permissions(&file.to_string_lossy()) {
                    Ok(value) => value_outcome(host_permissions_value(&value)),
                    Err(error) => error_outcome(error),
                }
            } else {
                match host_config::read_operations_permission(&file.to_string_lossy()) {
                    Ok(value) => value_outcome(operations_value(&value)),
                    Err(error) => error_outcome(error),
                }
            }
        }
        "approvedTargets" => {
            let state = input.get("state").cloned().unwrap_or(Value::Null);
            let permissions =
                match permissions_from_json(input.get("permissions").unwrap_or(&Value::Null)) {
                    Ok(value) => value,
                    Err(error) => return error_outcome(error),
                };
            let env = input.get("env").cloned().unwrap_or(Value::Null);
            let targets = match host_config::approved_targets(&state, &permissions, &env) {
                Ok(value) => value,
                Err(error) => return error_outcome(error),
            };
            let mut output = Map::new();
            let rows = state
                .get("repositories")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for row in rows {
                let host = row.get("host").and_then(Value::as_str).unwrap_or("");
                let name = row.get("name").and_then(Value::as_str).unwrap_or("");
                let key = repository_key(host, name);
                if let Some(target) = targets.get(&key) {
                    output.insert(
                        format!("{host}/{name}"),
                        json!({
                            "repo": target.repo,
                            "baseBranch": target.base_branch,
                            "gitlab": target.gitlab,
                            "origin": target.origin.href(),
                            "token": target.token,
                            "actorId": target.actor_id,
                        }),
                    );
                }
            }
            value_outcome(Value::Object(output))
        }
        "campaignHttp" => {
            let (options, calls, waits) = scripted_http(
                array(input, "responses"),
                number(input, "now").unwrap_or(1_000_000.0),
            );
            let authorization: Vec<(String, String)> = input
                .get("authorization")
                .and_then(Value::as_object)
                .map(|object| {
                    object
                        .iter()
                        .filter_map(|(key, value)| {
                            value.as_str().map(|text| (key.clone(), text.to_owned()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let http = match CampaignHttp::new(string(input, "base")?, authorization, options) {
                Ok(http) => http,
                Err(error) => return error_outcome(error),
            };
            let mut results = Vec::new();
            for call in array(input, "calls") {
                let call_options = call.get("options").unwrap_or(&Value::Null);
                let request = RequestOptions {
                    method: call_options
                        .get("method")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    body: call_options.get("body").cloned(),
                    absent: call_options
                        .get("absent")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    unavailable: call_options
                        .get("unavailable")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                };
                match http.request(
                    call.get("endpoint").and_then(Value::as_str).unwrap_or(""),
                    request,
                ) {
                    Ok(Some(value)) => results.push(json!({"ok": true, "value": value})),
                    Ok(None) => results.push(json!({"ok": true, "value": null})),
                    Err(error) => results.push(json!({"ok": false, "error": error_json(&error)})),
                }
            }
            value_outcome(json!({
                "results": results,
                "calls": calls.lock().unwrap().clone(),
                "waits": waits.lock().unwrap().clone(),
            }))
        }
        "forge" => {
            let target = host_target(input.get("target").unwrap_or(&Value::Null))?;
            let (options, calls, _) = scripted_http(array(input, "responses"), 1_000_000.0);
            let forge = match forge::open_forge(&target, options) {
                Ok(forge) => forge,
                Err(error) => return error_outcome(error),
            };
            let mut results = Vec::new();
            for action in array(input, "actions") {
                let call = action.get("call").and_then(Value::as_str).unwrap_or("");
                let outcome: CoreResult<Value> = match call {
                    "branch" => forge
                        .branch(action.get("name").and_then(Value::as_str).unwrap_or(""))
                        .map(|value| value.map(Value::String).unwrap_or(Value::Null)),
                    "find" => forge
                        .find(action.get("branch").and_then(Value::as_str).unwrap_or(""))
                        .map(|value| value.map(|number| json!(number)).unwrap_or(Value::Null)),
                    "create" => {
                        let expected = forge::RequestIdentity::from_value(
                            action.get("expected").unwrap_or(&Value::Null),
                        );
                        forge
                            .create(
                                &expected,
                                action.get("title").and_then(Value::as_str).unwrap_or(""),
                                action.get("body").and_then(Value::as_str).unwrap_or(""),
                            )
                            .map(|number| json!(number))
                    }
                    "request" => {
                        let expected = forge::RequestIdentity::from_value(
                            action.get("expected").unwrap_or(&Value::Null),
                        );
                        forge
                            .request(
                                action.get("number").and_then(Value::as_f64).unwrap_or(0.0),
                                &expected,
                            )
                            .map(|found| json!({"status": found.status.as_str(), "found": found.found}))
                    }
                    "close" => forge
                        .close(action.get("number").and_then(Value::as_f64).unwrap_or(0.0))
                        .map(|_| Value::Null),
                    "signals" => forge.signals(
                        action.get("number").and_then(Value::as_f64).unwrap_or(0.0),
                        action.get("head").and_then(Value::as_str).unwrap_or(""),
                        action.get("found").unwrap_or(&Value::Null),
                    ),
                    _ => Err(JsError::error("unknown forge action")),
                };
                match outcome {
                    Ok(value) => results.push(json!({"ok": true, "value": value})),
                    Err(error) => results.push(json!({"ok": false, "error": error_json(&error)})),
                }
            }
            let calls_log: Vec<Value> = calls
                .lock()
                .unwrap()
                .iter()
                .map(|call| {
                    let mut object = call.as_object().cloned().unwrap_or_default();
                    object.remove("redirect");
                    let body = match object.get("body") {
                        Some(Value::String(text)) => serde_json::from_str(text)
                            .unwrap_or_else(|_| Value::String(text.clone())),
                        Some(Value::Null) | None => Value::Null,
                        Some(other) => other.clone(),
                    };
                    object.insert("body".into(), body);
                    Value::Object(object)
                })
                .collect();
            value_outcome(json!({
                "requests": forge.requests,
                "results": results,
                "calls": calls_log,
            }))
        }
        "campaignRun" => {
            let action = string(input, "action")?;
            let mut state = input.get("state").cloned().unwrap_or(Value::Null);
            let clock_value = number(input, "clock").unwrap_or(0.0);
            let clock = move || clock_value;
            if action == "transition" {
                let index = number(input, "index").unwrap_or(0.0) as usize;
                let status = string(input, "status")?.to_owned();
                let row = state
                    .get_mut("repositories")
                    .and_then(Value::as_array_mut)
                    .and_then(|rows| rows.get_mut(index))
                    .ok_or_else(|| "missing repository".to_owned())?;
                if let Err(error) = campaign_run::transition(row, &status, &clock) {
                    return error_outcome(error);
                }
                return value_outcome(state);
            }
            if action == "gap" {
                let gap = campaign_run::gap(
                    &state,
                    number(input, "batch").unwrap_or(0.0),
                    number(input, "now").unwrap_or(0.0),
                );
                return value_outcome(gap.map(Value::String).unwrap_or(Value::Null));
            }
            if action == "control" {
                let control = string(input, "control")?.to_owned();
                let repository = input.get("repository").and_then(Value::as_str);
                let result =
                    campaign_run::control_campaign(&mut state, &control, repository, &clock);
                return match result {
                    Ok(()) => value_outcome(json!({"ok": true, "state": state})),
                    Err(error) => value_outcome(json!({
                        "ok": false,
                        "error": error_json(&error),
                        "state": state,
                    })),
                };
            }
            if action == "run" {
                let executed = Arc::new(Mutex::new(Vec::new()));
                let active = Arc::new(AtomicUsize::new(0));
                let peak = Arc::new(AtomicUsize::new(0));
                let execution = Execution {
                    executed: Arc::clone(&executed),
                    active,
                    peak: Arc::clone(&peak),
                    outcomes: input.get("outcomes").cloned().unwrap_or(Value::Null),
                    checkpoint: input
                        .get("checkpoint")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                };
                let capture_snapshots = input
                    .get("captureSnapshots")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let saves = AtomicUsize::new(0);
                let snapshots: Mutex<Vec<String>> = Mutex::new(Vec::new());
                let save = |state: &Value| -> CoreResult<()> {
                    saves.fetch_add(1, Ordering::SeqCst);
                    if capture_snapshots {
                        snapshots.lock().unwrap().push(format!(
                            "{}\n",
                            velella_ebb::validate::js::stringify(state, 2)
                        ));
                    }
                    Ok(())
                };
                let outcome = campaign_run::run_campaign(
                    &mut state,
                    &execution,
                    &save,
                    input
                        .get("oneBatch")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    &clock,
                );
                let envelope = match outcome {
                    Ok(result) => json!({"ok": true, "result": result}),
                    Err(error) => json!({"ok": false, "error": error_json(&error)}),
                };
                let mut map = match envelope {
                    Value::Object(map) => map,
                    _ => unreachable!(),
                };
                map.insert("state".into(), state);
                map.insert("saves".into(), json!(saves.load(Ordering::SeqCst)));
                if capture_snapshots {
                    map.insert("snapshots".into(), json!(snapshots.into_inner().unwrap()));
                }
                let mut executed_names = executed.lock().unwrap().clone();
                executed_names.sort();
                map.insert("executed".into(), json!(executed_names));
                return value_outcome(Value::Object(map));
            }
            Err(format!("unknown campaignRun action {action}"))
        }
        "runInputs" => {
            let directory = TempDir::new("inputs");
            let file = directory.join("inputs.json");
            if let Some(raw) = input.get("raw").and_then(Value::as_str) {
                std::fs::write(&file, raw).unwrap();
            }
            let inputs = match campaign_run::read_run_inputs(&file.to_string_lossy()) {
                Ok(inputs) => inputs,
                Err(error) => return error_outcome(error),
            };
            let mut output = Map::new();
            for (key, value) in inputs {
                let checkout = Path::new(&value.checkout)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let recording = Path::new(&value.recording)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                output.insert(
                    key,
                    json!({
                        "checkout": format!("<dir>/{checkout}"),
                        "recording": format!("<dir>/{recording}"),
                        "finding": value.finding,
                    }),
                );
            }
            value_outcome(Value::Object(output))
        }
        "planUtilities" => {
            let runs = array(input, "runs");
            match string(input, "action")? {
                "latestFailures" => {
                    serialize_outcome(offing::port::autopilot::plan::latest_failures(runs))
                }
                "testsPass" => {
                    value_outcome(Value::Bool(offing::port::autopilot::plan::tests_pass(runs)))
                }
                "acceptsBaseline" => {
                    let allowed: HashSet<String> =
                        string_list(input, "allowed").into_iter().collect();
                    value_outcome(Value::Bool(
                        offing::port::autopilot::plan::accepts_baseline(runs, &allowed),
                    ))
                }
                "replayLoopPrompt" => {
                    let packets = array(input, "packets");
                    let files = string_list(input, "files");
                    let redact = |text: &str| text.replace("SECRET", "***");
                    value_outcome(Value::String(
                        offing::port::autopilot::plan::replay_loop_prompt(
                            packets, runs, &files, &redact,
                        ),
                    ))
                }
                other => Err(format!("unknown planUtilities action {other}")),
            }
        }
        other => Err(format!("unknown campaign recording op: {other}")),
    }
}

#[test]
fn replays_the_campaign_module_recording() {
    replay(RECORDING, run_op).unwrap();
}

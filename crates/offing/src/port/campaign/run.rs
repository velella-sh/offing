//! Port of `src/campaign/run.ts`.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;
use serde_json::{Map, Value, json};

use crate::port::agent_drivers::result::read_json_file;
use crate::port::campaign::document::{invalid_campaign, read_campaign_state};
use crate::port::campaign::host_config::{campaign_token_names, process_environment};
use crate::port::campaign::proof::save_campaign_proof;
use crate::port::fleet_forecast::model::repository_key;
use crate::port::proof::document::{checked_autopilot_run, checked_verify_result};
use crate::port::required::{CoreResult, JsError, js_number, js_string};

pub type Save<'a> = dyn Fn(&Value) -> CoreResult<()> + Sync + 'a;
pub type Clock = dyn Fn() -> f64 + Send + Sync;
pub type Checkpoint<'a> = dyn Fn(&mut Value, &str) -> CoreResult<()> + Sync + 'a;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CampaignResult {
    Verified,
    Failed { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalInput {
    pub checkout: String,
    pub recording: String,
    pub finding: String,
}

pub type RunInputs = IndexMap<String, LocalInput>;

pub trait CampaignExecution: Send + Sync {
    fn execute(
        &self,
        repository: &mut Value,
        checkpoint: &Checkpoint<'_>,
    ) -> CoreResult<CampaignResult>;
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other.as_os_str()),
        }
    }
    result
}

fn resolve_against(base: &Path, value: &str) -> PathBuf {
    let path = Path::new(value);
    if path.is_absolute() {
        normalize_path(path)
    } else {
        normalize_path(&base.join(path))
    }
}

fn resolve_from_cwd(value: &str) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_against(&cwd, value)
}

struct LockGuard {
    file: Option<std::fs::File>,
    lock: PathBuf,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        self.file.take();
        let _ = std::fs::remove_file(&self.lock);
    }
}

fn open_lock(path: &str) -> CoreResult<LockGuard> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|_| {
        invalid_campaign("Cannot lock campaign state. Another command may be writing it.")
    })?;
    let written = file
        .write_all(std::process::id().to_string().as_bytes())
        .map_err(|error| JsError::error(error.to_string()));
    if let Err(error) = written {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    Ok(LockGuard {
        file: Some(file),
        lock: PathBuf::from(path),
    })
}

fn save_state(file: &str, content: &str) -> CoreResult<()> {
    let pending = format!("{file}.pending");
    let _ = std::fs::remove_file(&pending);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut handle = options
        .open(&pending)
        .map_err(|error| JsError::error(error.to_string()))?;
    handle
        .write_all(content.as_bytes())
        .map_err(|error| JsError::error(error.to_string()))?;
    handle
        .sync_all()
        .map_err(|error| JsError::error(error.to_string()))?;
    drop(handle);
    std::fs::rename(&pending, file).map_err(|error| JsError::error(error.to_string()))
}

/// ```typescript
/// updateCampaign<T>(file: string, use: (state: CampaignState, save: Save) => Promise<T>)
/// ```
pub fn update_campaign<T>(
    file: &str,
    use_fn: impl FnOnce(&mut Value, &Save<'_>) -> CoreResult<T>,
) -> CoreResult<T> {
    let path = std::fs::canonicalize(file).map_err(|error| JsError::error(error.to_string()))?;
    let path = path.to_string_lossy().into_owned();
    let lock_path = format!("{path}.lock");
    let _guard = open_lock(&lock_path)?;
    let mut state = read_campaign_state(&path)?;
    let save = |state: &Value| {
        let content = format!("{}\n", velella_ebb::validate::js::stringify(state, 2));
        save_state(&path, &content)
    };
    use_fn(&mut state, &save)
}

fn strict_object<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Map<String, Value>> {
    let object = value.as_object()?;
    if object.len() != keys.len() || !keys.iter().all(|key| object.contains_key(*key)) {
        return None;
    }
    Some(object)
}

fn string_min(value: Option<&Value>, max: Option<usize>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty() && max.is_none_or(|max| text.encode_utf16().count() <= max))
}

/// ```typescript
/// readRunInputs(file: string): Promise<ReadonlyMap<string, LocalInput>>
/// ```
pub fn read_run_inputs(file: &str) -> CoreResult<RunInputs> {
    let error = || {
        invalid_campaign(
            "Expected a JSON array of campaign host, name, checkout, finding and recording inputs.",
        )
    };
    let value = read_json_file(file, 1024.0 * 1024.0).ok();
    let rows = value.as_ref().and_then(Value::as_array).ok_or_else(error)?;
    let resolved = resolve_from_cwd(file);
    let folder = resolved
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("/"));
    let mut inputs = RunInputs::new();
    for row in rows {
        let object = strict_object(row, &["host", "name", "checkout", "recording", "finding"])
            .ok_or_else(error)?;
        let host = string_min(object.get("host"), None).ok_or_else(error)?;
        let name = string_min(object.get("name"), None).ok_or_else(error)?;
        let checkout = string_min(object.get("checkout"), None).ok_or_else(error)?;
        let recording = string_min(object.get("recording"), None).ok_or_else(error)?;
        let finding = string_min(object.get("finding"), Some(1024)).ok_or_else(error)?;
        let key = repository_key(host, name);
        if inputs.contains_key(&key) {
            return Err(invalid_campaign(
                "Campaign execution inputs repeat a repository.",
            ));
        }
        let checkout_path = resolve_against(&folder, checkout)
            .to_string_lossy()
            .into_owned();
        let recording_path = resolve_against(&folder, recording)
            .to_string_lossy()
            .into_owned();
        inputs.insert(
            key,
            LocalInput {
                checkout: checkout_path,
                recording: recording_path,
                finding: finding.to_owned(),
            },
        );
    }
    Ok(inputs)
}

/// ```typescript
/// result(state: string, reason?: string): CampaignResult
/// ```
pub fn result(state: &str, reason: Option<&str>) -> CampaignResult {
    if state == "done" {
        return CampaignResult::Verified;
    }
    let reason = reason.filter(|reason| valid_reason(reason));
    CampaignResult::Failed {
        reason: reason
            .map(str::to_owned)
            .unwrap_or_else(|| "autopilot-stopped".to_owned()),
    }
}

fn valid_reason(reason: &str) -> bool {
    let bytes = reason.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 120
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
}

fn autopilot_dir(run_id: &str) -> PathBuf {
    std::env::temp_dir().join(format!("offing-autopilot-{run_id}"))
}

/// ```typescript
/// previousRun(repository: CampaignRepository, runId: string): Promise<CampaignResult>
/// ```
pub fn previous_run(repository: &Value, run_id: &str) -> CampaignResult {
    let directory = autopilot_dir(run_id);
    let record_path = directory.join("autopilot-run.v1.json");
    let run = read_json_file(&record_path.to_string_lossy(), 1024.0 * 1024.0)
        .ok()
        .and_then(|value| checked_autopilot_run(&value).ok());
    let Some(run) = run else {
        return CampaignResult::Failed {
            reason: "missing-run-record".to_owned(),
        };
    };
    let checkout_id = run
        .get("checkout")
        .and_then(|checkout| checkout.get("id"))
        .and_then(Value::as_str);
    let base_commit = run
        .get("checkout")
        .and_then(|checkout| checkout.get("baseCommit"))
        .and_then(Value::as_str);
    let repository_commit = repository.get("commit").and_then(Value::as_str);
    if checkout_id != Some(run_id) || base_commit != repository_commit {
        return CampaignResult::Failed {
            reason: "missing-run-record".to_owned(),
        };
    }
    let state = run.get("state").and_then(Value::as_str).unwrap_or("");
    if state != "done" {
        return result(state, run.get("stopReason").and_then(Value::as_str));
    }
    let evidence_path = directory.join("final-verify-result.json");
    let verification = read_json_file(&evidence_path.to_string_lossy(), 4.0 * 1024.0 * 1024.0)
        .ok()
        .and_then(|value| checked_verify_result(&value).ok());
    let replay = run.get("replay");
    let tests = replay
        .and_then(|replay| replay.get("tests"))
        .and_then(Value::as_str);
    let replay_head = replay
        .and_then(|replay| replay.get("head"))
        .and_then(Value::as_str);
    let Some(verification) = verification else {
        return CampaignResult::Failed {
            reason: "missing-verification".to_owned(),
        };
    };
    let verdict = verification.get("verdict").and_then(Value::as_str);
    let before_commit = verification
        .get("before")
        .and_then(|before| before.get("commit"))
        .and_then(Value::as_str);
    let after_commit = verification
        .get("after")
        .and_then(|after| after.get("commit"))
        .and_then(Value::as_str);
    if tests != Some("passed")
        || verdict != Some("passed")
        || before_commit != repository_commit
        || after_commit != replay_head
    {
        return CampaignResult::Failed {
            reason: "missing-verification".to_owned(),
        };
    }
    CampaignResult::Verified
}

pub type LocalRunTests = dyn Fn(&str, f64, Option<&crate::port::autopilot::replay::CaptureFn>) -> CoreResult<Vec<Value>>
    + Send
    + Sync;
pub type LocalCreateReplay = dyn Fn(
        &str,
        crate::port::autopilot::replay::ReplayDriverOptions,
    ) -> CoreResult<Box<dyn crate::port::autopilot::replay::ReplayDriver>>
    + Send
    + Sync;

/// Deferred Autopilot seams used by local Campaign execution. Production wiring replaces the
/// default deferred backends once the peer packages land; tests inject local Git and recorded replies.
pub trait LocalAutopilotBackend: Send + Sync {
    fn worktree_backend(&self) -> Rc<dyn crate::port::autopilot::worktree::WorktreeBackend>;
    fn replay_backend(&self) -> Rc<dyn crate::port::autopilot::replay::ReplayBackend>;
}

pub struct DeferredLocalBackend;

impl LocalAutopilotBackend for DeferredLocalBackend {
    fn worktree_backend(&self) -> Rc<dyn crate::port::autopilot::worktree::WorktreeBackend> {
        Rc::new(crate::port::autopilot::worktree::DeferredWorktreeBackend)
    }

    fn replay_backend(&self) -> Rc<dyn crate::port::autopilot::replay::ReplayBackend> {
        Rc::new(crate::port::autopilot::replay::DeferredReplayBackend::default())
    }
}

struct CampaignReplayBackend {
    inner: Rc<dyn crate::port::autopilot::replay::ReplayBackend>,
    create_replay: Option<Arc<LocalCreateReplay>>,
}

impl crate::port::autopilot::replay::ReplayBackend for CampaignReplayBackend {
    fn plan_backend(&self) -> &dyn crate::port::autopilot::plan::PlanBackend {
        self.inner.plan_backend()
    }

    fn worktree_backend(&self) -> &dyn crate::port::autopilot::worktree::WorktreeBackend {
        self.inner.worktree_backend()
    }

    fn prepare_container_test_run(
        &self,
        tree: &str,
        capture: Option<&crate::port::autopilot::replay::CaptureFn>,
    ) -> CoreResult<crate::port::autopilot::replay::TestPlan> {
        self.inner.prepare_container_test_run(tree, capture)
    }

    fn create_replay_driver(
        &self,
        file: &str,
        options: crate::port::autopilot::replay::ReplayDriverOptions,
    ) -> CoreResult<Box<dyn crate::port::autopilot::replay::ReplayDriver>> {
        match &self.create_replay {
            Some(create) => create(file, options),
            None => self.inner.create_replay_driver(file, options),
        }
    }

    fn read_proposal_files(
        &self,
        tree: &str,
        paths: &[String],
        contains_secret: &dyn Fn(&str) -> bool,
    ) -> CoreResult<Vec<(String, String)>> {
        self.inner.read_proposal_files(tree, paths, contains_secret)
    }

    fn apply_agent_proposal(
        &self,
        tree: &str,
        proposal: &Value,
        permits: &dyn Fn(&str) -> bool,
        contains_secret: &dyn Fn(&str) -> bool,
        check: &dyn Fn() -> Option<String>,
        finish: &dyn Fn() -> Option<String>,
    ) -> CoreResult<crate::port::autopilot::replay::ApplyProposalResult> {
        self.inner
            .apply_agent_proposal(tree, proposal, permits, contains_secret, check, finish)
    }

    fn run_container_tests(&self, root: &str) -> CoreResult<Value> {
        self.inner.run_container_tests(root)
    }

    fn run_tests(&self) -> Option<crate::port::autopilot::replay::RunTests> {
        self.inner.run_tests()
    }
}

#[derive(Clone)]
pub struct LocalRunBackend {
    pub autopilot: Arc<dyn LocalAutopilotBackend>,
    pub run_tests: Option<Arc<LocalRunTests>>,
    pub create_replay: Option<Arc<LocalCreateReplay>>,
}

impl Default for LocalRunBackend {
    fn default() -> Self {
        Self {
            autopilot: Arc::new(DeferredLocalBackend),
            run_tests: None,
            create_replay: None,
        }
    }
}

impl LocalRunBackend {
    pub fn with_autopilot(autopilot: Arc<dyn LocalAutopilotBackend>) -> Self {
        Self {
            autopilot,
            ..Self::default()
        }
    }

    pub fn with_run_tests(mut self, run_tests: Arc<LocalRunTests>) -> Self {
        self.run_tests = Some(run_tests);
        self
    }

    pub fn with_create_replay(mut self, create_replay: Arc<LocalCreateReplay>) -> Self {
        self.create_replay = Some(create_replay);
        self
    }
}

fn performance_now() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

fn port_error(error: crate::port::offing_error::PortError) -> JsError {
    let converted = JsError::new(&error.name, error.message);
    match error.code {
        Some(code) => converted.with_code(code),
        None => converted,
    }
}

struct CheckoutGit {
    git: crate::port::autopilot::worktree::GitCall,
}

impl crate::port::github_action::autopilot_evidence::GitCommand for CheckoutGit {
    fn git(&self, _root: &str, args: &[String]) -> CoreResult<String> {
        (self.git)(args)
    }
}

pub struct LocalCampaign {
    state: Value,
    inputs: RunInputs,
    backend: LocalRunBackend,
    secret_env: Vec<String>,
}

/// ```typescript
/// localCampaign(state: CampaignState, inputs: ReadonlyMap<string, LocalInput>, backend: LocalRunBackend = {}): CampaignExecution
/// ```
pub fn local_campaign(
    state: &Value,
    inputs: &RunInputs,
    backend: LocalRunBackend,
) -> LocalCampaign {
    let env = process_environment();
    let secret_env = campaign_token_names(&env);
    LocalCampaign {
        state: state.clone(),
        inputs: inputs.clone(),
        backend,
        secret_env,
    }
}

impl CampaignExecution for LocalCampaign {
    fn execute(
        &self,
        repository: &mut Value,
        checkpoint: &Checkpoint<'_>,
    ) -> CoreResult<CampaignResult> {
        if let Some(run_id) = repository
            .get("run")
            .and_then(Value::as_str)
            .filter(|run| !run.is_empty())
        {
            return Ok(previous_run(repository, run_id));
        }
        let row_snapshot = repository.clone();
        let host = row_snapshot
            .get("host")
            .and_then(Value::as_str)
            .unwrap_or("");
        let name = row_snapshot
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let Some(matched) = self.inputs.get(&repository_key(host, name)) else {
            return Ok(CampaignResult::Failed {
                reason: "missing-local-input".to_owned(),
            });
        };
        let worktree_backend = self.backend.autopilot.worktree_backend();
        let replay_backend: Rc<dyn crate::port::autopilot::replay::ReplayBackend> =
            Rc::new(CampaignReplayBackend {
                inner: self.backend.autopilot.replay_backend(),
                create_replay: self.backend.create_replay.clone(),
            });
        let run_tests = self.backend.run_tests.as_ref().map(|hook| {
            let hook = Arc::clone(hook);
            Rc::new(
                move |tree: &str,
                      deadline: f64,
                      capture: Option<&crate::port::autopilot::replay::CaptureFn>| {
                    hook(tree, deadline, capture)
                },
            ) as crate::port::autopilot::replay::RunTests
        });
        let target = self
            .state
            .get("target")
            .filter(|value| js_truthy(value))
            .cloned();
        let target_value = target
            .clone()
            .and_then(|value| serde_json::from_value(value).ok());
        let mut run = crate::port::autopilot::state::start_run(&json!("prepare"))?;
        let mut recorded: Option<String> = None;
        let outcome = crate::port::autopilot::worktree::with_autopilot_worktree_with(
            matched.checkout.as_str(),
            &mut run,
            worktree_backend.as_ref(),
            |tree, checkout, run| {
                let checkout_value = run.get("checkout").filter(|value| js_truthy(value));
                let base_commit = checkout_value
                    .and_then(|checkout| checkout.get("baseCommit"))
                    .and_then(Value::as_str);
                let row_commit = row_snapshot.get("commit").and_then(Value::as_str);
                if checkout_value.is_none() || base_commit != row_commit {
                    return Err(invalid_campaign(
                        "Campaign checkout does not match its pinned commit.",
                    ));
                }
                let loaded = crate::port::config::load_config(Some(tree)).map_err(port_error)?;
                let config = loaded.as_ref().and_then(|config| config.get("autopilot"));
                let driver = config
                    .and_then(|autopilot| autopilot.get("driver"))
                    .and_then(Value::as_str);
                if driver != Some("replay") {
                    return Err(invalid_campaign(
                        "Campaign local execution requires an approved replay driver.",
                    ));
                }
                let env = process_environment();
                let evidence = Arc::new(Mutex::new(
                    crate::port::github_action::autopilot_evidence::autopilot_evidence(
                        &env,
                        &self.secret_env,
                    ),
                ));
                let canonical_evidence = Arc::clone(&evidence);
                let capture: crate::port::autopilot::replay::CaptureFn =
                    Rc::new(move |raw: &str| canonical_evidence.lock().unwrap().capture(raw));
                let configure_evidence = Arc::clone(&evidence);
                let configure: Rc<crate::port::autopilot::replay::ConfigureFn> =
                    Rc::new(move |config: &mut Value| -> CoreResult<()> {
                        let names: Vec<String> = config
                            .get("secretEnv")
                            .and_then(Value::as_array)
                            .map(|items| {
                                items
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default();
                        configure_evidence.lock().unwrap().configure(&names);
                        Ok(())
                    });
                let run_id = run
                    .get("checkout")
                    .and_then(|checkout| checkout.get("id"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        invalid_campaign("Campaign checkout does not match its pinned commit.")
                    })?
                    .to_owned();
                checkpoint(repository, &run_id)?;
                recorded = Some(run_id);
                let options = crate::port::autopilot::replay::LoopOptions {
                    file: matched.recording.clone(),
                    selection: crate::port::autopilot::plan::PlanOptions {
                        finding: Some(matched.finding.clone()),
                        target: target_value.clone(),
                        ..crate::port::autopilot::plan::PlanOptions::default()
                    },
                    allowed_baseline: HashSet::new(),
                    started: performance_now(),
                    report: None,
                    create_replay: None,
                    claude: None,
                    capture: Some(capture),
                    configure: Some(configure),
                    secret_env: Some(self.secret_env.clone()),
                };
                crate::port::autopilot::replay::run_replay_loop(
                    tree,
                    checkout,
                    run,
                    &options,
                    run_tests,
                    &replay_backend,
                )?;
                if run.get("state").and_then(Value::as_str) == Some("done") {
                    let git = CheckoutGit {
                        git: Rc::clone(&checkout.git),
                    };
                    let artifact = evidence.lock().unwrap().publish_with(
                        tree,
                        &checkout.evidence_directory,
                        run,
                        &git,
                    );
                    if let Ok(artifact) = artifact {
                        let files: Vec<(String, String)> = artifact
                            .get("files")
                            .and_then(Value::as_object)
                            .map(|files| {
                                files
                                    .iter()
                                    .filter_map(|(name, value)| {
                                        value.as_str().map(|text| (name.clone(), text.to_owned()))
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        save_campaign_proof(&checkout.evidence_directory, &row_snapshot, &files)?;
                    }
                }
                Ok(())
            },
        );
        let _ = outcome;
        if run.get("state").and_then(Value::as_str) == Some("done")
            && let Some(run_id) = recorded.as_deref()
        {
            return Ok(previous_run(&row_snapshot, run_id));
        }
        let state = run.get("state").and_then(Value::as_str).unwrap_or("");
        let reason = match run.get("stopReason") {
            None | Some(Value::Null) => "local-execution-refused".to_owned(),
            Some(value) if js_truthy(value) => js_string(Some(value)),
            Some(_) => String::new(),
        };
        Ok(result(state, Some(&reason)))
    }
}

fn parse_date_ms(value: &str) -> f64 {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|instant| instant.timestamp_millis() as f64)
        .unwrap_or(f64::NAN)
}

pub(crate) fn iso_string(millis: f64) -> CoreResult<String> {
    if !millis.is_finite() || millis.abs() > 8_640_000_000_000_000.0 {
        return Err(JsError::new("RangeError", "Invalid time value"));
    }
    let millis = millis.trunc() as i64;
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(millis)
        .map(|instant| instant.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .ok_or_else(|| JsError::new("RangeError", "Invalid time value"))
}

fn js_max(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left > right {
        left
    } else {
        right
    }
}

/// ```typescript
/// transition(row: CampaignRepository, status: RepositoryStatus, clock: Clock): void
/// ```
pub fn transition(row: &mut Value, status: &str, clock: &Clock) -> CoreResult<()> {
    let previous = row
        .get("transitions")
        .and_then(Value::as_array)
        .and_then(|transitions| transitions.last())
        .and_then(|transition| transition.get("at"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let previous_ms = previous.as_deref().map(parse_date_ms).unwrap_or(0.0);
    let at = iso_string(js_max((clock)(), previous_ms))?;
    let from = row.get("status").cloned().unwrap_or(Value::Null);
    let object = row
        .as_object_mut()
        .ok_or_else(|| JsError::type_error("campaign repository must be an object"))?;
    let mut entry = Map::new();
    entry.insert("from".into(), from);
    entry.insert("to".into(), Value::String(status.to_owned()));
    entry.insert("at".into(), Value::String(at));
    if let Some(transitions) = object.get_mut("transitions").and_then(Value::as_array_mut) {
        transitions.push(Value::Object(entry));
    } else {
        object.insert(
            "transitions".into(),
            Value::Array(vec![Value::Object(entry)]),
        );
    }
    object.insert("status".into(), Value::String(status.to_owned()));
    Ok(())
}

fn active(row: &Value) -> bool {
    matches!(
        row.get("status").and_then(Value::as_str),
        Some("queued" | "running")
    )
}

fn repositories(value: &Value) -> Vec<Value> {
    value
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn repositories_mut(value: &mut Value) -> CoreResult<&mut Vec<Value>> {
    value
        .get_mut("repositories")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| JsError::error("missing repositories"))
}

fn row_at_mut(value: &mut Value, index: usize) -> CoreResult<&mut Value> {
    repositories_mut(value)?
        .get_mut(index)
        .ok_or_else(|| JsError::error("missing repository"))
}

fn batch_indices(state: &Value, batch: f64) -> Vec<usize> {
    state
        .get("repositories")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .enumerate()
                .filter(|(_, row)| row.get("batch").and_then(Value::as_f64) == Some(batch))
                .map(|(index, _)| index)
                .collect()
        })
        .unwrap_or_default()
}

/// ```typescript
/// gap(state: CampaignState, batch: number, now: number): string | undefined
/// ```
pub fn gap(state: &Value, batch: f64, now: f64) -> Option<String> {
    let mut completed_at = 0.0f64;
    for row in repositories(state) {
        let row_batch = row.get("batch").and_then(Value::as_f64);
        if !row_batch.is_some_and(|value| value < batch) {
            continue;
        }
        if let Some(instant) = row
            .get("transitions")
            .and_then(Value::as_array)
            .and_then(|transitions| transitions.last())
            .and_then(|transition| transition.get("at"))
            .and_then(Value::as_str)
        {
            completed_at = js_max(completed_at, parse_date_ms(instant));
        }
    }
    let min_gap = state
        .get("batching")
        .and_then(|batching| batching.get("minGapMinutes"))
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let next = completed_at + min_gap * 60_000.0;
    if completed_at > 0.0 && next > now {
        iso_string(next).ok()
    } else {
        None
    }
}

fn run_row_shared(
    shared: &Arc<Mutex<Value>>,
    index: usize,
    execution: &dyn CampaignExecution,
    save: &Save<'_>,
    clock: &Clock,
) -> CoreResult<()> {
    {
        let mut guard = shared.lock().unwrap();
        let queued = {
            let row = row_at_mut(&mut guard, index)?;
            let queued = row.get("status").and_then(Value::as_str) == Some("queued");
            if queued {
                transition(row, "running", clock)?;
            }
            queued
        };
        if queued {
            save(&guard)?;
        }
    }
    let local_row = {
        let guard = shared.lock().unwrap();
        repositories(&guard)
            .get(index)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let checkpoint = |row: &mut Value, run_id: &str| -> CoreResult<()> {
        let object = row
            .as_object_mut()
            .ok_or_else(|| JsError::type_error("campaign repository must be an object"))?;
        object.insert("run".into(), Value::String(run_id.to_owned()));
        let mut guard = shared.lock().unwrap();
        let shared_row = row_at_mut(&mut guard, index)?;
        *shared_row = row.clone();
        save(&guard)
    };
    let mut execution_row = local_row;
    let outcome = execution.execute(&mut execution_row, &checkpoint);
    {
        let mut guard = shared.lock().unwrap();
        let row = row_at_mut(&mut guard, index)?;
        *row = execution_row;
    }
    let outcome = outcome?;
    let mut guard = shared.lock().unwrap();
    let row = row_at_mut(&mut guard, index)?;
    let status = match &outcome {
        CampaignResult::Verified => "verified",
        CampaignResult::Failed { reason } => {
            let object = row
                .as_object_mut()
                .ok_or_else(|| JsError::type_error("campaign repository must be an object"))?;
            object.insert("reason".into(), Value::String(reason.clone()));
            "failed"
        }
    };
    transition(row, status, clock)?;
    save(&guard)
}

fn run_batch_shared(
    shared: &Arc<Mutex<Value>>,
    indices: &[usize],
    concurrency: usize,
    execution: &dyn CampaignExecution,
    save: &Save<'_>,
    clock: &Clock,
) -> CoreResult<()> {
    let pending: Vec<usize> = {
        let guard = shared.lock().unwrap();
        let rows = repositories(&guard);
        indices
            .iter()
            .copied()
            .filter(|index| rows.get(*index).is_some_and(active))
            .collect()
    };
    let chunk_size = concurrency.max(1);
    for chunk in pending.chunks(chunk_size) {
        let results: Vec<CoreResult<()>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|index| {
                    let index = *index;
                    let shared = shared.clone();
                    scope.spawn(move || run_row_shared(&shared, index, execution, save, clock))
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| match handle.join() {
                    Ok(result) => result,
                    Err(_) => Err(JsError::error("campaign worker panicked")),
                })
                .collect()
        });
        if let Some(error) = results.into_iter().find_map(Result::err) {
            return Err(error);
        }
    }
    Ok(())
}

fn evaluate_batch_shared(
    shared: &Arc<Mutex<Value>>,
    number: f64,
    indices: &[usize],
    save: &Save<'_>,
) -> CoreResult<Option<String>> {
    let mut guard = shared.lock().unwrap();
    let rows = repositories(&guard);
    let failed = indices
        .iter()
        .filter(|index| {
            rows.get(**index)
                .and_then(|row| row.get("status"))
                .and_then(Value::as_str)
                == Some("failed")
        })
        .count();
    let max_failure_rate = guard
        .get("batching")
        .and_then(|batching| batching.get("maxFailureRate"))
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let object = guard
        .as_object_mut()
        .ok_or_else(|| JsError::type_error("campaign state must be an object"))?;
    object.insert(
        "checkedBatch".into(),
        velella_ebb::validate::js::number(number),
    );
    let total = indices.len();
    if total > 0 && failed as f64 / total as f64 > max_failure_rate {
        let reason = format!(
            "Batch {} paused: {}/{} failed (limit {}).",
            js_number(number),
            failed,
            total,
            js_number(max_failure_rate)
        );
        let mut rollout = Map::new();
        rollout.insert("state".into(), Value::String("paused".into()));
        rollout.insert("reason".into(), Value::String(reason.clone()));
        object.insert("rollout".into(), Value::Object(rollout));
        save(&guard)?;
        return Ok(Some(reason));
    }
    save(&guard)?;
    Ok(None)
}

fn recover_unchecked_batches(
    shared: &Arc<Mutex<Value>>,
    next_batch: f64,
    save: &Save<'_>,
) -> CoreResult<Option<String>> {
    let checked = {
        let guard = shared.lock().unwrap();
        match guard.get("checkedBatch") {
            Some(Value::Number(number)) => number.as_f64().unwrap_or(0.0),
            Some(Value::Null) | None => 0.0,
            _ => 0.0,
        }
    };
    let mut batch = checked + 1.0;
    while batch < next_batch {
        let indices = {
            let guard = shared.lock().unwrap();
            batch_indices(&guard, batch)
        };
        if indices.is_empty() {
            break;
        }
        if let Some(reason) = evaluate_batch_shared(shared, batch, &indices, save)? {
            return Ok(Some(reason));
        }
        batch += 1.0;
    }
    Ok(None)
}

fn rollout_reason(rollout: &Value) -> String {
    match rollout.get("reason") {
        Some(value) if !value.is_null() => js_string(Some(value)),
        _ => format!("Campaign {}.", js_string(rollout.get("state"))),
    }
}

/// ```typescript
/// runCampaign(state: CampaignState, execution: CampaignExecution, save: Save, oneBatch: boolean, clock: Clock = Date.now): Promise<string>
/// ```
pub fn run_campaign(
    state: &mut Value,
    execution: &dyn CampaignExecution,
    save: &Save<'_>,
    one_batch: bool,
    clock: &Clock,
) -> CoreResult<String> {
    let shared = Arc::new(Mutex::new(state.clone()));
    let outcome = run_campaign_inner(&shared, execution, save, one_batch, clock);
    {
        let guard = shared.lock().unwrap();
        *state = guard.clone();
    }
    outcome
}

fn run_campaign_inner(
    shared: &Arc<Mutex<Value>>,
    execution: &dyn CampaignExecution,
    save: &Save<'_>,
    one_batch: bool,
    clock: &Clock,
) -> CoreResult<String> {
    {
        let guard = shared.lock().unwrap();
        if let Some(rollout) = guard.get("rollout").filter(|value| js_truthy(value)) {
            return Ok(rollout_reason(rollout));
        }
    }
    loop {
        let (next_index, next_batch, upper) = {
            let guard = shared.lock().unwrap();
            let rows = repositories(&guard);
            let next_index = rows.iter().position(active);
            let next_batch = next_index
                .and_then(|index| rows[index].get("batch"))
                .and_then(Value::as_f64);
            let last_batch = rows
                .last()
                .and_then(|row| row.get("batch"))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let upper = next_batch.unwrap_or(last_batch + 1.0);
            (next_index, next_batch, upper)
        };
        if let Some(reason) = recover_unchecked_batches(shared, upper, save)? {
            return Ok(reason);
        }
        let Some(next_index) = next_index else {
            return Ok("No pending campaign batches.".to_owned());
        };
        let batch = next_batch.unwrap_or(upper);
        let due = {
            let guard = shared.lock().unwrap();
            gap(&guard, batch, (clock)())
        };
        if let Some(due) = due {
            return Ok(format!(
                "Batch {} can start after {}.",
                js_number(batch),
                due
            ));
        }
        let batch_rows = {
            let guard = shared.lock().unwrap();
            batch_indices(&guard, batch)
        };
        let concurrency = {
            let guard = shared.lock().unwrap();
            guard
                .get("batching")
                .and_then(|batching| batching.get("concurrency"))
                .and_then(Value::as_f64)
                .filter(|value| value.is_finite() && *value >= 1.0)
                .map(|value| value as usize)
                .unwrap_or(1)
        };
        let _ = next_index;
        run_batch_shared(shared, &batch_rows, concurrency, execution, save, clock)?;
        if let Some(reason) = evaluate_batch_shared(shared, batch, &batch_rows, save)? {
            return Ok(reason);
        }
        if one_batch {
            return Ok(format!("Finished batch {}.", js_number(batch)));
        }
    }
}

fn retry_campaign(state: &mut Value, repository: Option<&str>, clock: &Clock) -> CoreResult<()> {
    let rows = repositories(state);
    let matches_row = |row: &Value| {
        row.get("status").and_then(Value::as_str) == Some("failed")
            && match repository {
                None => true,
                Some(repository) => {
                    row.get("name").and_then(Value::as_str) == Some(repository)
                        || repository_key(
                            row.get("host").and_then(Value::as_str).unwrap_or(""),
                            row.get("name").and_then(Value::as_str).unwrap_or(""),
                        ) == repository
                }
            }
    };
    let matching: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| matches_row(row))
        .map(|(index, _)| index)
        .collect();
    if repository.is_some() && matching.len() != 1 {
        return Err(invalid_campaign(
            "Choose one failed repository by exact identity.",
        ));
    }
    let had_matches = !matching.is_empty();
    let mut checked = match state.get("checkedBatch") {
        None => None,
        Some(Value::Null) => Some(0.0),
        Some(Value::Number(number)) => Some(number.as_f64().unwrap_or(0.0)),
        Some(other) => Some(other.as_f64().unwrap_or(f64::NAN)),
    };
    for index in matching {
        let row_batch;
        {
            let row = row_at_mut(state, index)?;
            transition(row, "queued", clock)?;
            row_batch = row.get("batch").and_then(Value::as_f64).unwrap_or(f64::NAN);
            if let Some(object) = row.as_object_mut() {
                object.remove("run");
                object.remove("reason");
            }
        }
        if let Some(current) = checked {
            let next = row_batch - 1.0;
            checked = Some(if current.is_nan() || next.is_nan() {
                f64::NAN
            } else if current < next {
                current
            } else {
                next
            });
        }
    }
    if had_matches && let Some(value) = checked {
        let object = state
            .as_object_mut()
            .ok_or_else(|| JsError::type_error("campaign state must be an object"))?;
        object.insert(
            "checkedBatch".into(),
            velella_ebb::validate::js::number(value),
        );
    }
    Ok(())
}

/// ```typescript
/// controlCampaign(state: CampaignState, action: "pause" | "resume" | "retry" | "cancel", repository?: string, clock: Clock = Date.now): void
/// ```
pub fn control_campaign(
    state: &mut Value,
    action: &str,
    repository: Option<&str>,
    clock: &Clock,
) -> CoreResult<()> {
    if state
        .get("rollout")
        .and_then(|rollout| rollout.get("state"))
        .and_then(Value::as_str)
        == Some("cancelled")
    {
        return Err(invalid_campaign("This campaign was cancelled."));
    }
    match action {
        "pause" => {
            let mut rollout = Map::new();
            rollout.insert("state".into(), Value::String("paused".into()));
            let object = state
                .as_object_mut()
                .ok_or_else(|| JsError::type_error("campaign state must be an object"))?;
            object.insert("rollout".into(), Value::Object(rollout));
        }
        "resume" => {
            if let Some(object) = state.as_object_mut() {
                object.remove("rollout");
            }
        }
        "retry" => retry_campaign(state, repository, clock)?,
        "cancel" => {
            let count = repositories(state).len();
            for index in 0..count {
                let should_cancel = {
                    let row = row_at_mut(state, index)?;
                    let status = row.get("status").and_then(Value::as_str);
                    let pending_active = matches!(status, Some("queued" | "running"));
                    let verified_without_publication = status == Some("verified")
                        && row.get("publication").is_none_or(|value| !js_truthy(value));
                    pending_active || verified_without_publication || status == Some("failed")
                };
                if should_cancel {
                    let row = row_at_mut(state, index)?;
                    transition(row, "cancelled", clock)?;
                }
            }
            let mut rollout = Map::new();
            rollout.insert("state".into(), Value::String("cancelled".into()));
            let object = state
                .as_object_mut()
                .ok_or_else(|| JsError::type_error("campaign state must be an object"))?;
            object.insert("rollout".into(), Value::Object(rollout));
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    const VALID_STATE: &str =
        include_str!("../../../../../docs/spec/campaign/conformance/valid-state.json");

    fn temp_path(label: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "offing-run-{}-{}-{label}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ))
    }

    fn state_with_rows(count: usize) -> Value {
        let mut state: Value = velella_ebb::validate::js::parse(VALID_STATE).unwrap();
        let template = state["repositories"][0].clone();
        state["batching"] = json!({
            "size": 2,
            "concurrency": 2,
            "minGapMinutes": 5,
            "maxFailureRate": 0.5
        });
        let mut rows = Vec::new();
        for index in 0..count {
            let mut row = template.clone();
            row["name"] = json!(format!("example/repo-{index}"));
            row["batch"] = json!((index / 2) + 1);
            row["status"] = json!("queued");
            row["transitions"] = json!([]);
            rows.push(row);
        }
        state["repositories"] = Value::Array(rows);
        state
    }

    struct Recorder {
        started: Mutex<Vec<String>>,
        active: Mutex<usize>,
        peak: Mutex<usize>,
    }

    impl CampaignExecution for Recorder {
        fn execute(
            &self,
            repository: &mut Value,
            checkpoint: &Checkpoint<'_>,
        ) -> CoreResult<CampaignResult> {
            let name = repository["name"].as_str().unwrap_or("").to_owned();
            {
                let mut active = self.active.lock().unwrap();
                *active += 1;
                let mut peak = self.peak.lock().unwrap();
                *peak = (*peak).max(*active);
            }
            std::thread::sleep(Duration::from_millis(15));
            self.started.lock().unwrap().push(name.clone());
            checkpoint(repository, "test12")?;
            let mut active = self.active.lock().unwrap();
            *active -= 1;
            if name.ends_with("-0") {
                Ok(CampaignResult::Failed {
                    reason: "test-failure".to_owned(),
                })
            } else {
                Ok(CampaignResult::Verified)
            }
        }
    }

    #[test]
    fn run_campaign_batches_concurrently_and_checks_gaps() {
        let mut state = state_with_rows(6);
        let clock: Arc<Clock> = Arc::new(|| 1_795_827_600_000.0f64);
        let saved = Arc::new(Mutex::new(Vec::<String>::new()));
        let saved_log = saved.clone();
        let save = move |state: &Value| -> CoreResult<()> {
            saved_log
                .lock()
                .unwrap()
                .push(velella_ebb::validate::js::stringify(state, 0));
            Ok(())
        };
        let recorder = Recorder {
            started: Mutex::new(Vec::new()),
            active: Mutex::new(0),
            peak: Mutex::new(0),
        };
        let outcome = run_campaign(&mut state, &recorder, &save, true, &*clock).unwrap();
        assert_eq!(outcome, "Finished batch 1.");
        assert_eq!(*recorder.peak.lock().unwrap(), 2);
        assert_eq!(state["repositories"][0]["status"], json!("failed"));
        assert_eq!(state["repositories"][1]["status"], json!("verified"));
        let next = run_campaign(&mut state, &recorder, &save, false, &*clock).unwrap();
        assert!(next.starts_with("Batch 2 can start after "), "{next}");
        assert!(
            saved
                .lock()
                .unwrap()
                .iter()
                .any(|entry| entry.contains("\"run\":\"test12\""))
        );
    }

    #[test]
    fn failure_rate_pauses_and_retry_resumes_one_row() {
        let mut state = state_with_rows(2);
        state["batching"]["maxFailureRate"] = json!(0);
        let clock: Arc<Clock> = Arc::new(|| 1_795_827_600_000.0f64);
        let save = |_: &Value| -> CoreResult<()> { Ok(()) };
        let always_fail = AlwaysFail;
        let reason = run_campaign(&mut state, &always_fail, &save, true, &*clock).unwrap();
        assert_eq!(reason, "Batch 1 paused: 2/2 failed (limit 0).");
        assert_eq!(state["rollout"]["state"], json!("paused"));
        let reason = run_campaign(&mut state, &always_fail, &save, true, &*clock).unwrap();
        assert_eq!(reason, "Batch 1 paused: 2/2 failed (limit 0).");
        control_campaign(&mut state, "retry", Some("example/repo-0"), &*clock).unwrap();
        assert_eq!(state["repositories"][0]["status"], json!("queued"));
        assert_eq!(state["repositories"][1]["status"], json!("failed"));
        assert!(state["repositories"][0].get("run").is_none());
        let error =
            control_campaign(&mut state, "retry", Some("missing/repo"), &*clock).unwrap_err();
        assert_eq!(
            error.message,
            "Choose one failed repository by exact identity."
        );
        control_campaign(&mut state, "resume", None, &*clock).unwrap();
        assert!(state.get("rollout").is_none());
        control_campaign(&mut state, "cancel", None, &*clock).unwrap();
        assert_eq!(state["rollout"]["state"], json!("cancelled"));
        for row in state["repositories"].as_array().unwrap() {
            assert_eq!(row["status"], json!("cancelled"));
        }
        let error = control_campaign(&mut state, "resume", None, &*clock).unwrap_err();
        assert_eq!(error.message, "This campaign was cancelled.");
    }

    struct AlwaysFail;

    impl CampaignExecution for AlwaysFail {
        fn execute(
            &self,
            _repository: &mut Value,
            _checkpoint: &Checkpoint<'_>,
        ) -> CoreResult<CampaignResult> {
            Ok(CampaignResult::Failed {
                reason: "test-failure".to_owned(),
            })
        }
    }

    #[test]
    fn read_run_inputs_resolves_relative_paths_and_rejects_duplicates() {
        let file = temp_path("inputs.json");
        let contents = json!([
            {
                "host": "https://github.com",
                "name": "example/service",
                "checkout": "repo",
                "recording": "./turns.json",
                "finding": "finding-1"
            }
        ]);
        std::fs::write(&file, contents.to_string()).unwrap();
        let inputs = read_run_inputs(&file.to_string_lossy()).unwrap();
        let key = repository_key("https://github.com", "example/service");
        let input = inputs.get(&key).unwrap();
        let folder = file.parent().unwrap();
        assert_eq!(input.checkout, folder.join("repo").to_string_lossy());
        assert_eq!(input.recording, folder.join("turns.json").to_string_lossy());
        let duplicated = json!([
            {"host": "h", "name": "n", "checkout": "a", "recording": "b", "finding": "f"},
            {"host": "h", "name": "n", "checkout": "c", "recording": "d", "finding": "g"}
        ]);
        std::fs::write(&file, duplicated.to_string()).unwrap();
        let error = read_run_inputs(&file.to_string_lossy()).unwrap_err();
        assert_eq!(
            error.message,
            "Campaign execution inputs repeat a repository."
        );
        std::fs::write(&file, json!([{"host": "h"}]).to_string()).unwrap();
        let error = read_run_inputs(&file.to_string_lossy()).unwrap_err();
        assert_eq!(
            error.message,
            "Expected a JSON array of campaign host, name, checkout, finding and recording inputs."
        );
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn update_campaign_locks_saves_and_cleans_up() {
        let file = temp_path("state.json");
        std::fs::write(&file, VALID_STATE).unwrap();
        let path_text = file.to_string_lossy().into_owned();
        let value = update_campaign(&path_text, |state, save| {
            state["checkedBatch"] = json!(1);
            save(state)?;
            Ok("ok")
        })
        .unwrap();
        assert_eq!(value, "ok");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.ends_with("}\n"));
        assert!(text.contains("\"checkedBatch\": 1"));
        assert!(!Path::new(&format!("{path_text}.lock")).exists());
        let lock = format!("{path_text}.lock");
        std::fs::write(&lock, "active").unwrap();
        let error = update_campaign(&path_text, |_, _| Ok(())).unwrap_err();
        assert_eq!(
            error.message,
            "Cannot lock campaign state. Another command may be writing it."
        );
        let _ = std::fs::remove_file(&lock);
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn transition_and_gap_follow_timestamps() {
        let mut row = json!({"status": "queued", "batch": 1, "transitions": []});
        let clock: Arc<Clock> = Arc::new(|| 1_700_000_000_000.0f64);
        let earlier: Arc<Clock> = Arc::new(|| 1_600_000_000_000.0f64);
        transition(&mut row, "running", &*clock).unwrap();
        transition(&mut row, "verified", &*earlier).unwrap();
        let transitions = row["transitions"].as_array().unwrap();
        assert_eq!(transitions.len(), 2);
        assert_eq!(transitions[0]["at"], json!("2023-11-14T22:13:20.000Z"));
        assert_eq!(transitions[1]["at"], json!("2023-11-14T22:13:20.000Z"));
        let state = json!({
            "batching": {"minGapMinutes": 5, "size": 1, "concurrency": 1, "maxFailureRate": 0},
            "repositories": [row]
        });
        let parsed = parse_date_ms("2023-11-14T22:13:20.000Z");
        let gap_value = gap(&state, 2.0, parsed + 60_000.0).unwrap();
        assert_eq!(gap_value, "2023-11-14T22:18:20.000Z");
        assert!(gap(&state, 2.0, parsed + 10.0 * 60_000.0).is_none());
        assert!(gap(&state, 1.0, parsed).is_none());
    }

    struct RowMutator;

    impl CampaignExecution for RowMutator {
        fn execute(
            &self,
            repository: &mut Value,
            checkpoint: &Checkpoint<'_>,
        ) -> CoreResult<CampaignResult> {
            repository["touched"] = json!("before");
            checkpoint(repository, "run-1")?;
            assert_eq!(repository["run"], json!("run-1"));
            repository["after"] = json!(true);
            Ok(CampaignResult::Verified)
        }
    }

    #[test]
    fn execution_mutations_and_checkpoint_run_reach_saved_state() {
        let mut state = state_with_rows(1);
        let saved: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let save_sink = Arc::clone(&saved);
        let save = move |current: &Value| -> CoreResult<()> {
            save_sink.lock().unwrap().push(current.clone());
            Ok(())
        };
        let clock: Arc<Clock> = Arc::new(|| 1_700_000_000_000.0f64);
        let outcome = run_campaign(&mut state, &RowMutator, &save, false, &*clock).unwrap();
        assert_eq!(outcome, "No pending campaign batches.");
        let row = &state["repositories"][0];
        assert_eq!(row["status"], json!("verified"));
        assert_eq!(row["touched"], json!("before"));
        assert_eq!(row["run"], json!("run-1"));
        assert_eq!(row["after"], json!(true));
        let snapshots = saved.lock().unwrap();
        assert!(
            snapshots.iter().any(|snapshot| {
                snapshot["repositories"][0]["run"] == json!("run-1")
                    && snapshot["repositories"][0]["touched"] == json!("before")
            }),
            "checkpoint snapshot carries live row mutations"
        );
    }
}

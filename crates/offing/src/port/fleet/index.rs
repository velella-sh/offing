//! Port of `src/fleet/index.ts`.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use chrono::{SecondsFormat, Utc};
use serde_json::{Map, Value};

use crate::port::cache_paths::default_cache_directory;
use crate::port::codeowners::CODEOWNERS_LOCATIONS;
use crate::port::config::CONFIG_FILE_NAME;
use crate::port::ebb_data::get_active_data;
use crate::port::fleet::cache::{fleet_cache_key, read_fleet_cache, write_fleet_cache};
use crate::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use crate::port::fleet::remote::valid_commit;
use crate::port::fleet_forecast::capture::{capture_forecast, ownership_locations};
use crate::port::fleet_policy::reference::parse_policy_reference;
use crate::port::required::{CoreResult, JsError};
use crate::port::version::VERSION;
use crate::port::workspaces::glob_to_reg_exp;
use crate::types::ScanResult;

const UPGRADE_PATHS: [&str; 1] = ["vendor/modules.txt"];

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn string_list(options: &Value, key: &str) -> Option<Vec<String>> {
    options.get(key).and_then(Value::as_array).map(|items| {
        items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect()
    })
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|value| value != 0.0 && !value.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

/// Optional evidence needed for the pinned scan, kept as an injectable boundary.
pub trait FleetDependencies: Send + Sync {
    fn base_selection(&self) -> FleetSelection;
    fn campaign_input_paths(&self) -> Vec<String> {
        Vec::new()
    }
    fn scan_tree(&self, directory: &str, scanned_at: &str) -> CoreResult<ScanResult>;
    fn observe_scan(
        &self,
        _repository: &FleetRepository,
        _commit: &str,
        _report: &ScanResult,
    ) -> CoreResult<()> {
        Ok(())
    }
    fn policy_compliance(&self, report: &ScanResult, options: &Value) -> CoreResult<Value>;
    fn campaign_evidence(&self, report: &ScanResult, day: &str) -> CoreResult<Value>;
    fn what_if_evidence(&self, report: &ScanResult, options: &Value) -> CoreResult<Value>;
    fn read_lineage_inputs(&self, directory: &str) -> CoreResult<Value>;
    fn load_image_rules(&self) -> CoreResult<Vec<Value>>;
    fn build_image_lineage(&self, sources: &[Value], rules: &[Value]) -> CoreResult<Value>;
    fn rollup(&self, entries: &[Value]) -> CoreResult<Value>;
    fn on_progress(&self, _event: &Value) {}
}

pub struct DefaultFleetDependencies;

fn deferred(module: &str, function: &str) -> JsError {
    JsError::error(format!("deferred: {module}::{function} is not wired yet"))
}

impl FleetDependencies for DefaultFleetDependencies {
    fn base_selection(&self) -> FleetSelection {
        // Deferred detector-inputs: production wiring supplies the built-in detector selection.
        FleetSelection::new(Vec::new(), |_| false)
    }
    fn scan_tree(&self, _directory: &str, _scanned_at: &str) -> CoreResult<ScanResult> {
        Err(deferred("scan-builtins", "scanWithBuiltIns"))
    }
    fn policy_compliance(&self, _report: &ScanResult, _options: &Value) -> CoreResult<Value> {
        Err(deferred("fleet-policy/compliance", "fleetPolicyCompliance"))
    }
    fn campaign_evidence(&self, _report: &ScanResult, _day: &str) -> CoreResult<Value> {
        Err(deferred("campaign/select", "captureCampaignEvidence"))
    }
    fn what_if_evidence(&self, _report: &ScanResult, _options: &Value) -> CoreResult<Value> {
        Err(deferred("what-if", "simulateScan"))
    }
    fn read_lineage_inputs(&self, _directory: &str) -> CoreResult<Value> {
        Err(deferred("lineage/inputs", "readLineageInputs"))
    }
    fn load_image_rules(&self) -> CoreResult<Vec<Value>> {
        Err(deferred(
            "detectors/container/image-lifecycle",
            "loadImageRules",
        ))
    }
    fn build_image_lineage(&self, _sources: &[Value], _rules: &[Value]) -> CoreResult<Value> {
        Err(deferred("lineage/index", "buildImageLineage"))
    }
    fn rollup(&self, entries: &[Value]) -> CoreResult<Value> {
        let all_empty = entries.iter().all(|entry| {
            entry
                .get("report")
                .and_then(|report| report.get("findings"))
                .and_then(Value::as_array)
                .is_none_or(|findings| findings.is_empty())
        });
        if !all_empty {
            return Err(deferred("rollup", "rollup"));
        }
        let severities: Map<String, Value> = ["info", "low", "medium", "high", "critical"]
            .into_iter()
            .map(|severity| (severity.into(), Value::from(0)))
            .collect();
        let mut by_repository = Vec::new();
        let mut seen = HashSet::new();
        for entry in entries {
            let name = string_field(entry, "repository").to_owned();
            if !seen.insert(name.clone()) {
                continue;
            }
            by_repository.push(serde_json::json!({
                "name": name,
                "findings": 0,
                "severities": severities,
                "deadlines": [],
            }));
        }
        Ok(serde_json::json!({
            "schemaVersion": "offing.rollup.v1",
            "repositories": by_repository.len(),
            "findings": 0,
            "severities": severities,
            "byProduct": [],
            "byOwner": [],
            "byRepository": by_repository,
            "deadlines": [],
        }))
    }
}

pub struct FleetContext {
    pub host: Arc<dyn FleetHost>,
    pub deps: Arc<dyn FleetDependencies>,
    pub data_version: String,
    pub cache: String,
    pub fingerprint: String,
    pub scanned_at: String,
    pub no_cache: bool,
    pub campaign: bool,
    pub forecast: Option<Value>,
    pub what_if: Option<Value>,
    pub policy: Option<String>,
    pub image_lineage: bool,
    pub observe_scan: bool,
    pub selection: FleetSelection,
    pub campaign_paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetInput {
    pub repo: FleetRepository,
    pub pin: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RepositoryScan {
    pub state: Value,
    pub findings: Vec<Value>,
    pub lineage: Option<Value>,
    pub bytes_fetched: f64,
}

struct PinnedScan {
    findings: Vec<Value>,
    lineage: Option<Value>,
    bytes_fetched: f64,
    compliance: Option<Value>,
    forecast_evidence: Option<Value>,
    campaign_evidence: Option<Value>,
    what_if_evidence: Option<Value>,
}

fn posix_basename(name: &str) -> &str {
    let trimmed = name.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    }
}

/// ```typescript
/// matches(name: string, patterns: readonly string[] = []): boolean
/// ```
pub fn matches(name: &str, patterns: Option<&[String]>) -> bool {
    let leaf = posix_basename(name);
    patterns
        .unwrap_or(&[])
        .iter()
        .map(|pattern| glob_to_reg_exp(pattern))
        .any(|pattern| pattern.is_match(name) || pattern.is_match(leaf))
}

fn in_requested_list(name: &str, repositories: Option<&[String]>) -> bool {
    repositories.is_none_or(|repositories| {
        repositories
            .iter()
            .any(|value| value == name || value == posix_basename(name))
    })
}

/// ```typescript
/// fleetSkipReason(repo: FleetRepository, options: FleetOptions, pinned: boolean): string | undefined
/// ```
pub fn fleet_skip_reason(repo: &FleetRepository, options: &Value, pinned: bool) -> Option<String> {
    if repo.disabled {
        return Some("Repository is disabled.".into());
    }
    if repo.archived && !truthy(options.get("includeArchived")) {
        return Some("Repository is archived.".into());
    }
    if repo.fork && !truthy(options.get("includeForks")) {
        return Some("Repository is a fork.".into());
    }
    if repo.default_branch.is_none() && !pinned {
        return Some("Repository has no default branch.".into());
    }
    let repositories = string_list(options, "repositories");
    if !in_requested_list(&repo.name, repositories.as_deref()) {
        return Some("Repository is not in the requested list.".into());
    }
    let include = string_list(options, "include");
    let exclude = string_list(options, "exclude");
    let include_mismatch = include
        .as_ref()
        .is_some_and(|values| !values.is_empty() && !matches(&repo.name, Some(values)));
    if include_mismatch || matches(&repo.name, exclude.as_deref()) {
        return Some("Repository did not match the name filters.".into());
    }
    if let Some(topics_value) = options.get("topics").filter(|value| truthy(Some(value)))
        && let Some(topics) = topics_value.as_array()
    {
        let all_match = topics
            .iter()
            .filter_map(Value::as_str)
            .all(|topic| repo.topics.iter().any(|found| found == topic));
        if !all_match {
            return Some("Repository did not match the topic filters.".into());
        }
    }
    None
}

fn is_safe_rule_id(rule_id: &str) -> bool {
    let bytes = rule_id.as_bytes();
    if bytes.is_empty() || bytes.len() > 160 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..].iter().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(*byte, b'.' | b'_' | b'-')
    })
}

fn is_deadline_text(deadline: &str) -> bool {
    let bytes = deadline.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

/// ```typescript
/// safeFindings(findings: readonly RollupFinding[]): RollupFinding[]
/// ```
pub fn safe_findings(findings: &[Value]) -> Vec<Value> {
    findings
        .iter()
        .map(|finding| {
            let rule_id = string_field(finding, "ruleId");
            let mut output = Map::new();
            output.insert(
                "ruleId".into(),
                Value::String(if is_safe_rule_id(rule_id) {
                    rule_id.to_owned()
                } else {
                    "other".into()
                }),
            );
            output.insert(
                "severity".into(),
                finding.get("severity").cloned().unwrap_or(Value::Null),
            );
            if let Some(deadline) = finding.get("deadline").and_then(Value::as_str)
                && !deadline.is_empty()
                && is_deadline_text(deadline)
            {
                output.insert("deadline".into(), Value::String(deadline.to_owned()));
            }
            Value::Object(output)
        })
        .collect()
}

/// ```typescript
/// selectedInputs(context: FleetContext): FleetSelection
/// ```
pub fn selected_inputs(context: &FleetContext) -> FleetSelection {
    let mut locations: Vec<String> = Vec::new();
    let mut push = |location: String| {
        if !locations.contains(&location) {
            locations.push(location);
        }
    };
    if let Some(forecast) = &context.forecast {
        let gitlab = forecast.get("gitlab").and_then(Value::as_bool) == Some(true);
        for location in ownership_locations(gitlab) {
            push(location);
        }
    }
    if context.policy.is_some() {
        push(CONFIG_FILE_NAME.to_owned());
        for location in CODEOWNERS_LOCATIONS {
            push(location.to_owned());
        }
    }
    if context.campaign {
        for location in &context.campaign_paths {
            push(location.clone());
        }
    }
    if context.what_if.is_some() {
        for location in UPGRADE_PATHS {
            push(location.to_owned());
        }
    }
    if locations.is_empty() {
        return context.selection.clone();
    }
    let mut patterns = context.selection.patterns.clone();
    for location in &locations {
        patterns.push(format!("/{location}"));
    }
    let base = context.selection.clone();
    FleetSelection::new(patterns, move |file| {
        base.includes(file) || locations.iter().any(|location| location == file)
    })
}

fn temporary_directory() -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "offing-fleet-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).map_err(|error| JsError::error(error.to_string()))?;
    Ok(path.to_string_lossy().into_owned())
}

enum ScanError {
    Host(FleetHostError),
    Other,
}

impl From<FleetHostError> for ScanError {
    fn from(error: FleetHostError) -> Self {
        Self::Host(error)
    }
}

impl From<JsError> for ScanError {
    fn from(_error: JsError) -> Self {
        Self::Other
    }
}

fn scan_pinned(
    context: &FleetContext,
    repository: &FleetRepository,
    commit: &str,
) -> Result<PinnedScan, ScanError> {
    let directory = temporary_directory()?;
    let result = (|| -> Result<PinnedScan, ScanError> {
        let selection = selected_inputs(context);
        let bytes_fetched = context
            .host
            .fetch_files_at_commit(repository, commit, &directory, &selection)
            .map_err(ScanError::Host)?;
        let report = context.deps.scan_tree(&directory, &context.scanned_at)?;
        if context.observe_scan {
            context.deps.observe_scan(repository, commit, &report)?;
        }
        let compliance = match &context.policy {
            Some(policy) => Some(context.deps.policy_compliance(
                &report,
                &serde_json::json!({
                    "root": directory,
                    "reference": policy,
                    "repository": repository.name,
                    "today": context.scanned_at.chars().take(10).collect::<String>(),
                }),
            )?),
            None => None,
        };
        let forecast_evidence = match &context.forecast {
            Some(forecast) => {
                let gitlab = forecast.get("gitlab").and_then(Value::as_bool) == Some(true);
                Some(capture_forecast(&report, gitlab)?)
            }
            None => None,
        };
        let campaign_evidence = if context.campaign {
            Some(context.deps.campaign_evidence(
                &report,
                &context.scanned_at.chars().take(10).collect::<String>(),
            )?)
        } else {
            None
        };
        let what_if_evidence = match &context.what_if {
            Some(what_if) => Some(context.deps.what_if_evidence(&report, what_if)?),
            None => None,
        };
        let lineage = if context.image_lineage {
            let mut inputs = context.deps.read_lineage_inputs(&directory)?;
            if let Some(object) = inputs.as_object_mut() {
                object.insert(
                    "repository".into(),
                    serde_json::json!({
                        "name": repository.name,
                        "host": context.host.origin(),
                        "commit": commit,
                    }),
                );
            }
            Some(inputs)
        } else {
            None
        };
        let findings_value =
            serde_json::to_value(&report.findings).map_err(|_| ScanError::Other)?;
        let findings = safe_findings(findings_value.as_array().map_or(&[], Vec::as_slice));
        Ok(PinnedScan {
            findings,
            lineage,
            bytes_fetched,
            compliance,
            forecast_evidence,
            campaign_evidence,
            what_if_evidence,
        })
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

fn state_object(
    repository: &FleetRepository,
    context: &FleetContext,
    commit: Option<&str>,
    status: &str,
    reason: Option<&str>,
) -> Map<String, Value> {
    let mut state = Map::new();
    state.insert("name".into(), Value::String(repository.name.clone()));
    state.insert(
        "host".into(),
        Value::String(context.host.origin().to_owned()),
    );
    state.insert(
        "defaultBranch".into(),
        repository
            .default_branch
            .clone()
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    state.insert(
        "commit".into(),
        commit
            .map(|value| Value::String(value.to_owned()))
            .unwrap_or(Value::Null),
    );
    state.insert("status".into(), Value::String(status.to_owned()));
    state.insert(
        "reason".into(),
        reason
            .map(|value| Value::String(value.to_owned()))
            .unwrap_or(Value::Null),
    );
    state
}

fn scan_one(
    repo: &FleetRepository,
    context: &FleetContext,
    options: &Value,
    pin: Option<&str>,
) -> RepositoryScan {
    if let Some(skip) = fleet_skip_reason(repo, options, pin.is_some()) {
        return RepositoryScan {
            state: Value::Object(state_object(repo, context, None, "skipped", Some(&skip))),
            findings: Vec::new(),
            lineage: None,
            bytes_fetched: 0.0,
        };
    }
    let mut commit: Option<String> = pin.map(str::to_owned);
    let outcome = (|| -> Result<RepositoryScan, ScanError> {
        let head = match pin {
            Some(pin) => pin.to_owned(),
            None => context
                .host
                .read_default_branch_head(repo)
                .map_err(ScanError::Host)?,
        };
        if !valid_commit(&head) {
            return Err(ScanError::Host(FleetHostError::new(
                "Invalid fleet commit SHA.",
            )));
        }
        commit = Some(head.clone());
        let key = fleet_cache_key(&[
            context.fingerprint.clone(),
            context.host.origin().to_owned(),
            repo.name.clone(),
            head.clone(),
        ])?;
        let cached = if context.no_cache {
            None
        } else {
            read_fleet_cache(&context.cache, &key)?
        };
        if let Some(cached) = cached {
            return Ok(RepositoryScan {
                state: Value::Object(state_object(repo, context, Some(&head), "cached", None)),
                findings: cached,
                lineage: None,
                bytes_fetched: 0.0,
            });
        }
        let pinned = scan_pinned(context, repo, &head)?;
        if !context.no_cache {
            let _ = write_fleet_cache(&context.cache, &key, &pinned.findings);
        }
        let mut state = state_object(repo, context, Some(&head), "scanned", None);
        if let Some(compliance) = &pinned.compliance {
            state.insert("compliance".into(), compliance.clone());
        }
        if let Some(forecast) = &pinned.forecast_evidence {
            state.insert("forecastEvidence".into(), forecast.clone());
        }
        if let Some(what_if) = &pinned.what_if_evidence {
            state.insert("whatIfEvidence".into(), what_if.clone());
        }
        if let Some(campaign) = &pinned.campaign_evidence {
            state.insert("campaignEvidence".into(), campaign.clone());
        }
        Ok(RepositoryScan {
            state: Value::Object(state),
            findings: pinned.findings,
            lineage: pinned.lineage,
            bytes_fetched: pinned.bytes_fetched,
        })
    })();
    match outcome {
        Ok(scan) => scan,
        Err(error) => {
            let reason = match error {
                ScanError::Host(error) => error.message,
                ScanError::Other => "Could not scan the pinned tree.".into(),
            };
            RepositoryScan {
                state: Value::Object(state_object(
                    repo,
                    context,
                    commit.as_deref(),
                    "failed",
                    Some(&reason),
                )),
                findings: Vec::new(),
                lineage: None,
                bytes_fetched: 0.0,
            }
        }
    }
}

/// ```typescript
/// needsPinnedInputs(options: FleetOptions): boolean
/// ```
pub fn needs_pinned_inputs(options: &Value) -> bool {
    truthy(options.get("campaign"))
        || truthy(options.get("forecast"))
        || truthy(options.get("whatIf"))
        || options.get("policy").is_some()
        || truthy(options.get("imageLineage"))
        || truthy(options.get("observeScan"))
        || truthy(options.get("noCache"))
}

fn resolve_path(path: &str) -> CoreResult<String> {
    let candidate = Path::new(path);
    let combined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| JsError::error(error.to_string()))?
            .join(candidate)
    };
    let mut normal = PathBuf::new();
    for component in combined.components() {
        match component {
            Component::Prefix(prefix) => normal.push(prefix.as_os_str()),
            Component::RootDir => normal.push(Path::new("/")),
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            Component::Normal(part) => normal.push(part),
        }
    }
    Ok(normal.to_string_lossy().into_owned())
}

fn environment_value() -> Value {
    Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    )
}

/// ```typescript
/// fleetContext(host: FleetHost, options: FleetOptions): Promise<FleetContext>
/// ```
pub fn fleet_context(
    host: Arc<dyn FleetHost>,
    options: &Value,
    deps: Arc<dyn FleetDependencies>,
) -> Result<FleetContext, FleetHostError> {
    let data = get_active_data().map_err(|error| FleetHostError::new(error.message))?;
    let data_version = data
        .info
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let read_as_of = |value: Option<&Value>| -> Option<String> {
        match value {
            Some(Value::String(text)) => Some(text.clone()),
            _ => None,
        }
    };
    let as_of = read_as_of(options.get("asOf"))
        .or_else(|| {
            options
                .get("forecast")
                .and_then(|forecast| read_as_of(forecast.get("asOf")))
        })
        .or_else(|| {
            options
                .get("whatIf")
                .and_then(|what_if| read_as_of(what_if.get("asOf")))
        });
    if let Some(as_of) = &as_of
        && !velella_ebb::registry::is_iso_date(&Value::String(as_of.clone()))
    {
        return Err(FleetHostError::new("--as-of needs a date (YYYY-MM-DD)."));
    }
    let scanned_at = match &as_of {
        Some(as_of) => format!("{as_of}T00:00:00.000Z"),
        None => Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
    };
    let base_selection = deps.base_selection();
    let mut parts = vec![
        VERSION.to_owned(),
        data_version.clone(),
        scanned_at.chars().take(10).collect(),
    ];
    parts.extend(base_selection.patterns.iter().cloned());
    let fingerprint =
        fleet_cache_key(&parts).map_err(|error| FleetHostError::new(error.message))?;
    let policy = match options.get("policy").filter(|value| truthy(Some(value))) {
        Some(Value::String(reference)) => {
            let parsed = parse_policy_reference(reference)
                .map_err(|error| FleetHostError::new(error.message))?;
            Some(if parsed.is_some() {
                reference.clone()
            } else {
                resolve_path(reference).map_err(|error| FleetHostError::new(error.message))?
            })
        }
        Some(_) => None,
        None => None,
    };
    let cache = match options.get("cacheDirectory").and_then(Value::as_str) {
        Some(directory) => directory.to_owned(),
        None => {
            let env = environment_value();
            let default = default_cache_directory(Some(&env), None, None)
                .map_err(|error| FleetHostError::new(error.message))?;
            Path::new(&default)
                .join("fleet-v1")
                .to_string_lossy()
                .into_owned()
        }
    };
    Ok(FleetContext {
        host,
        deps: deps.clone(),
        data_version,
        cache,
        fingerprint,
        scanned_at,
        no_cache: needs_pinned_inputs(options),
        campaign: truthy(options.get("campaign")),
        forecast: options
            .get("forecast")
            .filter(|value| truthy(Some(value)))
            .cloned(),
        what_if: options
            .get("whatIf")
            .filter(|value| truthy(Some(value)))
            .cloned(),
        policy,
        image_lineage: truthy(options.get("imageLineage")),
        observe_scan: truthy(options.get("observeScan")),
        selection: base_selection,
        campaign_paths: deps.campaign_input_paths(),
    })
}

fn pins_from_options(options: &Value) -> Option<Vec<(String, Option<String>, String)>> {
    let pins = options.get("pins")?.as_array()?;
    Some(
        pins.iter()
            .map(|pin| {
                (
                    string_field(pin, "repository").to_owned(),
                    pin.get("branch").and_then(Value::as_str).map(str::to_owned),
                    string_field(pin, "commit").to_owned(),
                )
            })
            .collect(),
    )
}

/// ```typescript
/// fleetInputs(host: FleetHost, namespace: string, pins?: readonly FleetPin[])
/// ```
pub fn fleet_inputs(
    host: &dyn FleetHost,
    namespace: &str,
    pins: Option<&[(String, Option<String>, String)]>,
) -> Result<Vec<FleetInput>, FleetHostError> {
    if let Some(pins) = pins {
        return Ok(pins
            .iter()
            .map(|(repository, branch, commit)| FleetInput {
                repo: FleetRepository {
                    name: repository.clone(),
                    default_branch: branch.clone(),
                    archived: false,
                    fork: false,
                    disabled: false,
                    topics: Vec::new(),
                },
                pin: Some(commit.clone()),
            })
            .collect());
    }
    let mut repos = host.list_repositories(namespace)?;
    repos.sort_by(|left, right| crate::port::collation::locale_compare(&left.name, &right.name));
    Ok(repos
        .into_iter()
        .map(|repo| FleetInput { repo, pin: None })
        .collect())
}

/// ```typescript
/// scanFleet(host: FleetHost, namespace: string, options: FleetOptions = {}): Promise<FleetResult>
/// ```
pub fn scan_fleet(
    host: Arc<dyn FleetHost>,
    namespace: &str,
    options: Option<&Value>,
) -> Result<Value, FleetHostError> {
    scan_fleet_with(host, namespace, options, Arc::new(DefaultFleetDependencies))
}

pub fn scan_fleet_with(
    host: Arc<dyn FleetHost>,
    namespace: &str,
    options: Option<&Value>,
    deps: Arc<dyn FleetDependencies>,
) -> Result<Value, FleetHostError> {
    let empty = Value::Object(Map::new());
    let options = options.unwrap_or(&empty);
    let jobs = match options.get("jobs") {
        None | Some(Value::Null) => 4.0,
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    };
    if !jobs.is_finite() || jobs.fract() != 0.0 || jobs < 1.0 || jobs > 16.0 {
        return Err(FleetHostError::new(
            "Fleet concurrency must be an integer between 1 and 16.",
        ));
    }
    let context = fleet_context(host.clone(), options, deps.clone())?;
    let pins = pins_from_options(options);
    let inputs = fleet_inputs(host.as_ref(), namespace, pins.as_deref())?;
    let mut results = Vec::with_capacity(inputs.len());
    for input in &inputs {
        let result = scan_one(&input.repo, &context, options, input.pin.as_deref());
        let mut progress = match &result.state {
            Value::Object(state) => state.clone(),
            _ => Map::new(),
        };
        progress.insert("bytesFetched".into(), js_number_value(result.bytes_fetched));
        deps.on_progress(&Value::Object(progress));
        results.push(result);
    }
    fleet_result(&results, &context)
}

fn js_number_value(value: f64) -> Value {
    velella_ebb::validate::js::number(value)
}

/// ```typescript
/// fleetResult(results: readonly RepositoryScan[], context: FleetContext): Promise<FleetResult>
/// ```
pub fn fleet_result(
    results: &[RepositoryScan],
    context: &FleetContext,
) -> Result<Value, FleetHostError> {
    let entries: Vec<Value> = results
        .iter()
        .map(|result| {
            serde_json::json!({
                "repository": string_field(&result.state, "name"),
                "report": { "findings": result.findings },
            })
        })
        .collect();
    let aggregated = context
        .deps
        .rollup(&entries)
        .map_err(|error| FleetHostError::new(error.message))?;
    let Value::Object(mut fleet) = aggregated else {
        return Err(FleetHostError::new("Aggregate rollup is not an object."));
    };
    fleet.insert(
        "schemaVersion".into(),
        Value::String("offing.fleet.v1".into()),
    );
    fleet.insert(
        "repositoryStatus".into(),
        Value::Array(results.iter().map(|result| result.state.clone()).collect()),
    );
    if context.forecast.is_some() {
        fleet.insert(
            "forecastAsOf".into(),
            Value::String(context.scanned_at.chars().take(10).collect()),
        );
        fleet.insert(
            "dataVersion".into(),
            Value::String(context.data_version.clone()),
        );
    }
    if context.image_lineage {
        let sources: Vec<Value> = results
            .iter()
            .filter_map(|result| result.lineage.clone())
            .collect();
        let rules = context
            .deps
            .load_image_rules()
            .map_err(|error| FleetHostError::new(error.message))?;
        let lineage = context
            .deps
            .build_image_lineage(&sources, &rules)
            .map_err(|error| FleetHostError::new(error.message))?;
        fleet.insert("imageLineage".into(), lineage);
    }
    Ok(Value::Object(fleet))
}

pub fn default_cache_directory_env() -> CoreResult<String> {
    let env = environment_value();
    let default = default_cache_directory(Some(&env), None, None)?;
    Ok(Path::new(&default)
        .join("fleet-v1")
        .to_string_lossy()
        .into_owned())
}

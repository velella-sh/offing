#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use offing::port::agent_drivers::replay::{ReplayGuardrails, run_container_driver_with_hooks};
use offing::port::autopilot::limits::budget::BudgetUsage;
use offing::port::autopilot::limits::scope::PathScope;
use offing::port::autopilot::plan::{FixReport, PlanBackend, PlanOptions};
use offing::port::autopilot::replay::{
    AfterTurn, BeforeTurn, CaptureFn, ConfigureFn, CreateReplayDriver, ReplayBackend, ReplayDriver,
    ReplayDriverOptions, ReplayOutput, RunTests, TestPlan,
};
use offing::port::autopilot::worktree::{AutopilotCheckout, GitCall, RawGit, WorktreeBackend};
use offing::port::campaign::run::{LocalAutopilotBackend, LocalCreateReplay, LocalRunTests};
use offing::port::required::{CoreResult, JsError};
use offing::port::verify_result::identify_scan;
use offing::types::{
    Confidence, FilePatch, Finding, Plan, PlanItem, PlanSchema, PlanSummary, ScanResult,
    ScanResultSchemaVersion, Severity, SourceLocation, Wave,
};
use serde_json::{Value, json};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

pub struct TempDir {
    pub path: std::path::PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "offing-{prefix}-{}-{id}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    pub fn path_string(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn native_path(root: &Path, parts: &[&str]) -> String {
    let mut path = root.to_path_buf();
    for part in parts {
        path.push(part);
    }
    path.to_string_lossy().into_owned()
}

pub fn write_file(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, content).unwrap();
}

pub fn git_command(root: &str, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn init_repo(root: &Path) {
    let root = root.to_string_lossy().into_owned();
    git_command(&root, &["init", "-q"]);
    git_command(&root, &["config", "core.autocrlf", "false"]);
    git_command(&root, &["config", "core.safecrlf", "false"]);
    git_command(&root, &["add", "."]);
    git_command(
        &root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "fixture",
        ],
    );
}

pub fn head_commit(root: &str) -> String {
    git_command(root, &["rev-parse", "HEAD"]).trim().to_owned()
}

pub fn remove_worktree(root: &str, run_id: &str) {
    let directory = std::env::temp_dir().join(format!("offing-autopilot-{run_id}"));
    let tree = directory.join("checkout");
    let _ = Command::new("git")
        .args(["worktree", "remove", "--force"])
        .arg(&tree)
        .current_dir(root)
        .output();
    let _ = std::fs::remove_dir_all(&directory);
}

fn finding(
    id: &str,
    rule: &str,
    detector: &str,
    title: &str,
    path: &str,
    line: Option<f64>,
) -> Finding {
    Finding {
        id: id.into(),
        rule_id: rule.into(),
        detector: detector.into(),
        title: title.into(),
        summary: "fixture finding".into(),
        severity: Severity::Medium,
        confidence: Confidence::Exact,
        location: SourceLocation {
            path: path.into(),
            line,
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: None,
        requires: None,
        deadline: None,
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

pub fn synthetic_scan(root: &str) -> ScanResult {
    let mut findings = Vec::new();
    if let Ok(dockerfile) = std::fs::read_to_string(Path::new(root).join("Dockerfile"))
        && dockerfile.contains("MAINTAINER")
    {
        findings.push(finding(
            "container.dockerfile.maintainer",
            "container.dockerfile.maintainer",
            "container",
            "Dockerfile MAINTAINER is deprecated",
            "Dockerfile",
            Some(2.0),
        ));
    }
    if let Ok(manifest) = std::fs::read_to_string(Path::new(root).join("package.json"))
        && manifest.contains("\"request\"")
    {
        findings.push(finding(
            "npm.package.request.deprecated",
            "npm.package.request.deprecated",
            "npm",
            "The request package is deprecated",
            "package.json",
            Some(1.0),
        ));
    }
    ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: root.to_owned(),
        scanned_at: "2026-11-27T00:00:00.000Z".into(),
        identity: None,
        image: None,
        policy: None,
        findings,
        jobs: None,
        unclassified: None,
        diagnostics: Vec::new(),
        selection: None,
        data: None,
        suppressions: None,
        as_of: None,
        coverage: None,
        incompatibilities: None,
    }
}

fn packet(finding: &Finding) -> Value {
    let mut files = vec![finding.location.path.clone()];
    if finding.location.path == "package.json" {
        files.push("Dockerfile".into());
    }
    json!({
        "schemaVersion": "offing.context.v1",
        "findingId": finding.id,
        "affectedFiles": files,
    })
}

fn dockerfile_patch(root: &str) -> Option<FilePatch> {
    let content = std::fs::read_to_string(Path::new(root).join("Dockerfile")).ok()?;
    let lines: Vec<&str> = content.lines().collect();
    let index = lines
        .iter()
        .position(|line| line.starts_with("MAINTAINER"))?;
    let replacement = "LABEL org.opencontainers.image.authors=\"Fixture Team\"";
    let mut diff =
        String::from("diff --git a/Dockerfile b/Dockerfile\n--- a/Dockerfile\n+++ b/Dockerfile\n");
    diff.push_str(&format!("@@ -1,{} +1,{} @@\n", lines.len(), lines.len()));
    for (line_index, line) in lines.iter().enumerate() {
        if line_index == index {
            diff.push_str(&format!("-{line}\n+{replacement}\n"));
        } else {
            diff.push_str(&format!(" {line}\n"));
        }
    }
    Some(FilePatch {
        path: "Dockerfile".into(),
        diff,
        warnings: None,
    })
}

#[derive(Clone, Default)]
pub struct SyntheticBackend {
    pub replays: Arc<AtomicUsize>,
    pub tests: Arc<AtomicUsize>,
    pub events: Arc<Mutex<Vec<String>>>,
}

impl SyntheticBackend {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, event: &str) {
        self.events.lock().unwrap().push(event.to_owned());
    }
}

impl WorktreeBackend for SyntheticBackend {
    fn git_runner(&self) -> Rc<RawGit> {
        Rc::new(|root, args, _input, env| {
            let mut command = Command::new("git");
            command.args(args);
            command.current_dir(root);
            command.stdin(Stdio::null());
            if let Some(env) = env.and_then(Value::as_object) {
                let mut has_path = false;
                for (key, value) in env {
                    if let Some(text) = value.as_str() {
                        if key == "PATH" {
                            has_path = true;
                        }
                        command.env(key, text);
                    }
                }
                if !has_path && let Ok(path) = std::env::var("PATH") {
                    command.env("PATH", path);
                }
                if let Ok(home) = std::env::var("HOME") {
                    command.env("HOME", home);
                }
            }
            let output = command
                .output()
                .map_err(|error| JsError::error(error.to_string()))?;
            if !output.status.success() {
                return Err(JsError::error(
                    String::from_utf8_lossy(&output.stderr).trim().to_owned(),
                ));
            }
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        })
    }

    fn plan_fix_report(&self, scan: &ScanResult) -> CoreResult<FixReport> {
        let has_request = scan
            .findings
            .iter()
            .any(|finding| finding.rule_id == "npm.package.request.deprecated");
        let patches = if has_request
            && scan
                .findings
                .iter()
                .any(|finding| finding.rule_id == "container.dockerfile.maintainer")
        {
            dockerfile_patch(&scan.root).into_iter().collect()
        } else {
            Vec::new()
        };
        Ok(FixReport {
            patches,
            refusals: Vec::new(),
        })
    }

    fn render_patches(&self, patches: &[FilePatch]) -> CoreResult<String> {
        Ok(patches
            .iter()
            .map(|patch| patch.diff.as_str())
            .collect::<Vec<_>>()
            .join(""))
    }

    fn scan_with_builtins(&self, root: &str, _no_cache: bool) -> CoreResult<ScanResult> {
        Ok(synthetic_scan(root))
    }
}

impl PlanBackend for SyntheticBackend {
    fn scan_repository(&self, root: &str, _no_cache: bool) -> CoreResult<ScanResult> {
        Ok(synthetic_scan(root))
    }

    fn build_plan(&self, scan: &ScanResult) -> CoreResult<Plan> {
        let mut items = Vec::new();
        let mut ids = Vec::new();
        for finding in &scan.findings {
            ids.push(finding.id.clone());
            items.push(PlanItem {
                id: finding.id.clone(),
                finding_id: finding.id.clone(),
                title: finding.title.clone(),
                severity: finding.severity,
                touches: vec![finding.location.path.clone()],
                branch: format!("offing/{}", finding.detector),
                wave: 0.0,
                effort: None,
            });
        }
        Ok(Plan {
            schema: PlanSchema::OffingPlanV1,
            waves: if ids.is_empty() {
                Vec::new()
            } else {
                vec![Wave {
                    index: 0.0,
                    item_ids: ids,
                }]
            },
            summary: PlanSummary {
                items: items.len() as f64,
                waves: if items.is_empty() { 0.0 } else { 1.0 },
                by_severity: BTreeMap::new(),
            },
            items,
            upgrades: None,
        })
    }

    fn build_finding_packet(
        &self,
        scan: &ScanResult,
        finding_id: &str,
        _worktree: &str,
    ) -> CoreResult<Value> {
        let finding = scan
            .findings
            .iter()
            .find(|finding| finding.id == finding_id)
            .ok_or_else(|| JsError::error(format!("missing finding {finding_id}")))?;
        Ok(packet(finding))
    }

    fn create_migration_packet(&self, scan: &ScanResult, finding_id: &str) -> CoreResult<Value> {
        self.build_finding_packet(scan, finding_id, &scan.root)
    }

    fn select_test_plan(&self, _root: &str, configured: &Value) -> CoreResult<Value> {
        Ok(configured.clone())
    }

    fn fix_plan_report(&self, scan: &ScanResult) -> CoreResult<FixReport> {
        WorktreeBackend::plan_fix_report(self, scan)
    }
}

impl ReplayBackend for SyntheticBackend {
    fn plan_backend(&self) -> &dyn PlanBackend {
        self
    }

    fn worktree_backend(&self) -> &dyn WorktreeBackend {
        self
    }

    fn prepare_container_test_run(
        &self,
        tree: &str,
        _capture: Option<&CaptureFn>,
    ) -> CoreResult<TestPlan> {
        let loaded = offing::port::config::load_config(Some(tree))
            .map_err(|error| JsError::new(&error.name, error.message))?;
        let config = loaded
            .and_then(|config| config.get("autopilot").cloned())
            .ok_or_else(|| JsError::error("missing autopilot config"))?;
        Ok(TestPlan {
            config,
            run: Rc::new(|_| Err(JsError::error("fixture test plan is injected"))),
        })
    }
}

impl LocalAutopilotBackend for SyntheticBackend {
    fn worktree_backend(&self) -> Rc<dyn WorktreeBackend> {
        Rc::new(self.clone())
    }

    fn replay_backend(&self) -> Rc<dyn ReplayBackend> {
        Rc::new(self.clone())
    }
}

struct InProcessDriver {
    file: String,
    guardrails: ReplayGuardrails,
    before: Option<Rc<BeforeTurn>>,
    after: Option<Rc<AfterTurn>>,
    events: Option<Arc<Mutex<Vec<String>>>>,
}

impl ReplayDriver for InProcessDriver {
    fn run(&mut self, input: &Value) -> CoreResult<ReplayOutput> {
        if let Some(events) = &self.events {
            events.lock().unwrap().push("replay".into());
        }
        type LocalBefore =
            dyn Fn(usize) -> CoreResult<Box<offing::port::agent_drivers::replay::PermitPredicate>>;
        type LocalAfter = dyn Fn(usize, &[String], BudgetUsage) -> CoreResult<bool>;
        let before_hook = self.before.as_ref().map(|hook| {
            let hook = Rc::clone(hook);
            move |number: usize| -> CoreResult<Box<offing::port::agent_drivers::replay::PermitPredicate>> {
                let scope: PathScope = hook(number as f64)?;
                Ok(Box::new(move |path: &str| scope.permits(path))
                    as Box<offing::port::agent_drivers::replay::PermitPredicate>)
            }
        });
        let after_hook = self.after.as_ref().map(|hook| {
            let hook = Rc::clone(hook);
            move |number: usize, files: &[String], usage: BudgetUsage| -> CoreResult<bool> {
                hook(number as f64, files, &usage)
            }
        });
        let before_ref: Option<&LocalBefore> = before_hook.as_ref().map(|hook| hook as _);
        let after_ref: Option<&LocalAfter> = after_hook.as_ref().map(|hook| hook as _);
        let value = run_container_driver_with_hooks(
            &self.file,
            Some(&self.guardrails),
            None,
            before_ref,
            after_ref,
            input,
        )?;
        Ok(ReplayOutput::from_value(&value))
    }
}

fn build_in_process_driver(
    file: &str,
    options: ReplayDriverOptions,
    events: Option<Arc<Mutex<Vec<String>>>>,
) -> CoreResult<Box<dyn ReplayDriver>> {
    let guardrails = ReplayGuardrails {
        config: options.config.clone(),
        packets: options.packets.clone(),
        test_files: options.test_files.clone(),
        environment: None,
        now: None,
        started: Some(options.started),
        used: options.used.clone(),
        before_turn: None,
        after_turn: None,
    };
    Ok(Box::new(InProcessDriver {
        file: file.to_owned(),
        guardrails,
        before: options.before_turn,
        after: options.after_turn,
        events,
    }))
}

pub fn create_in_process_replay(events: Option<Arc<Mutex<Vec<String>>>>) -> Rc<CreateReplayDriver> {
    Rc::new(move |file, options| build_in_process_driver(file, options, events.clone()))
}

pub fn local_create_replay(events: Arc<Mutex<Vec<String>>>) -> Arc<LocalCreateReplay> {
    Arc::new(move |file, options| build_in_process_driver(file, options, Some(Arc::clone(&events))))
}

fn test_run_from_phase(
    command: &[&str],
    phase: &str,
    capture: Option<&CaptureFn>,
) -> CoreResult<Value> {
    let passed = phase == "done";
    let failure_name = if phase == "baseline" {
        "baseline-red"
    } else {
        "current-red"
    };
    let stdout_raw = format!("fixture test log for {phase}\n");
    let stderr_raw = String::new();
    let safe_stdout = match capture {
        Some(capture) => capture(&stdout_raw)?,
        None => stdout_raw,
    };
    let safe_stderr = match capture {
        Some(capture) => capture(&stderr_raw)?,
        None => stderr_raw,
    };
    let attempt = if passed {
        json!({
            "exitCode": 0,
            "durationMs": 1,
            "status": "passed",
            "totals": {"tests": 1, "passed": 1, "failed": 0, "skipped": 0},
            "failures": [],
            "logs": {
                "stdout": {"sha256": offing::port::proof::document::digest(&safe_stdout), "tail": ""},
                "stderr": {"sha256": offing::port::proof::document::digest(&safe_stderr), "tail": ""}
            }
        })
    } else {
        json!({
            "exitCode": 1,
            "durationMs": 1,
            "status": "failed",
            "totals": {"tests": 1, "passed": 0, "failed": 1, "skipped": 0},
            "failures": [{
                "name": if phase == "baseline" { "baseline-red" } else { failure_name },
                "message": format!("assertion failed in {phase}"),
                "file": "tests/check.cjs"
            }],
            "logs": {
                "stdout": {"sha256": offing::port::proof::document::digest(&safe_stdout), "tail": ""},
                "stderr": {"sha256": offing::port::proof::document::digest(&safe_stderr), "tail": ""}
            }
        })
    };
    Ok(json!({
        "schemaVersion": "offing.test-run.v1",
        "command": command,
        "attempts": [attempt],
        "flaky": []
    }))
}

pub fn fixture_run_tests(backend: SyntheticBackend) -> Arc<LocalRunTests> {
    Arc::new(
        move |tree: &str, _deadline: f64, capture: Option<&CaptureFn>| {
            backend.tests.fetch_add(1, Ordering::SeqCst);
            backend.record("tests");
            let state = std::fs::read_to_string(Path::new(tree).join("tests/state.txt"))
                .unwrap_or_else(|_| "done".into());
            let phase = state.trim();
            Ok(vec![test_run_from_phase(
                &["node", "tests/check.cjs"],
                phase,
                capture,
            )?])
        },
    )
}

pub fn loop_run_tests(backend: SyntheticBackend) -> RunTests {
    let backend = backend.clone();
    Rc::new(
        move |tree: &str, _deadline: f64, capture: Option<&CaptureFn>| {
            backend.tests.fetch_add(1, Ordering::SeqCst);
            backend.record("tests");
            let state = std::fs::read_to_string(Path::new(tree).join("tests/state.txt"))
                .unwrap_or_else(|_| "done".into());
            let phase = state.trim();
            Ok(vec![test_run_from_phase(
                &["node", "tests/check.cjs"],
                phase,
                capture,
            )?])
        },
    )
}

pub fn capture_from_evidence(
    evidence: &Arc<Mutex<offing::port::github_action::autopilot_evidence::AutopilotEvidence>>,
) -> CaptureFn {
    let evidence = Arc::clone(evidence);
    Rc::new(move |raw: &str| evidence.lock().unwrap().capture(raw))
}

pub fn configure_from_evidence(
    evidence: &Arc<Mutex<offing::port::github_action::autopilot_evidence::AutopilotEvidence>>,
) -> Rc<ConfigureFn> {
    let evidence = Arc::clone(evidence);
    Rc::new(move |config: &mut Value| {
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
        evidence.lock().unwrap().configure(&names);
        Ok(())
    })
}

pub fn allowed_paths<'a>(paths: &'a [&'a str]) -> std::collections::HashSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

pub fn loop_options(
    file: String,
    finding: Option<&str>,
    allowed_baseline: &[&str],
    capture: CaptureFn,
    configure: Rc<ConfigureFn>,
    create: Rc<CreateReplayDriver>,
    started: f64,
) -> offing::port::autopilot::replay::LoopOptions {
    offing::port::autopilot::replay::LoopOptions {
        file,
        selection: PlanOptions {
            finding: finding.map(str::to_owned),
            ..PlanOptions::default()
        },
        allowed_baseline: allowed_paths(allowed_baseline),
        started,
        report: None,
        create_replay: Some(create),
        claude: None,
        capture: Some(capture),
        configure: Some(configure),
        secret_env: Some(Vec::new()),
    }
}

pub fn setup_loop_fixture(root: &Path) -> String {
    write_file(root, "tests/check.cjs", "process.exitCode = 0;\n");
    write_file(root, "tests/state.txt", "baseline\n");
    write_file(
        root,
        "Dockerfile",
        "FROM node:24\nMAINTAINER Fixture Team <fixture@example.invalid>\n",
    );
    write_file(
        root,
        "package.json",
        &format!(
            "{}\n",
            json!({
                "name": "loop-fixture",
                "scripts": {"test": "node tests/check.cjs"},
                "dependencies": {"request": "2.88.2"}
            })
        ),
    );
    write_file(
        root,
        ".offing.json",
        &json!({
            "autopilot": {
                "driver": "replay",
                "tests": [["node", "tests/check.cjs"]],
                "budget": {"run": {"turns": 4, "wallTimeMs": 120000}}
            }
        })
        .to_string(),
    );
    init_repo(root);
    head_commit(&root.to_string_lossy())
}

pub fn write_recording(root: &Path, turns: Vec<Value>) -> String {
    let path = root.join("turns.json");
    std::fs::write(
        &path,
        serde_json::to_string(&json!({
            "schemaVersion": "offing.agent-replay.v1",
            "turns": turns,
        }))
        .unwrap(),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
}

pub fn setup_local_campaign_fixture(root: &Path) -> (String, String) {
    write_file(
        root,
        "Dockerfile",
        "FROM node:24\nMAINTAINER Fixture Team <fixture@example.invalid>\n",
    );
    write_file(
        root,
        ".offing.json",
        &json!({
            "autopilot": {
                "driver": "replay",
                "tests": [["node", "tests/check.cjs"]],
                "secretEnv": ["CAMPAIGN_SYNTHETIC_SECRET"]
            }
        })
        .to_string(),
    );
    write_file(
        root,
        "package.json",
        &format!(
            "{}\n",
            json!({
                "name": "campaign-fixture",
                "scripts": {"test": "node tests/check.cjs"}
            })
        ),
    );
    write_file(root, "tests/check.cjs", "process.exitCode = 0;\n");
    init_repo(root);
    let commit = head_commit(&root.to_string_lossy());
    let recording = root
        .parent()
        .unwrap_or(root)
        .join("local-campaign-turns.json");
    std::fs::write(
        &recording,
        serde_json::to_string(&json!({
            "schemaVersion": "offing.agent-replay.v1",
            "turns": [{
                "Dockerfile": "FROM node:24\nLABEL org.opencontainers.image.authors=\"Fixture Team\"\n"
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    (commit, recording.to_string_lossy().into_owned())
}

pub fn parse_json_file(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn resume_scan_flag(scan: &ScanResult) -> CoreResult<ScanResult> {
    identify_scan(scan)
}

struct CheckoutGit {
    git: GitCall,
}

impl offing::port::github_action::autopilot_evidence::GitCommand for CheckoutGit {
    fn git(&self, _root: &str, args: &[String]) -> CoreResult<String> {
        (self.git)(args)
    }
}

pub fn publish_terminal_proof(
    evidence: &Arc<Mutex<offing::port::github_action::autopilot_evidence::AutopilotEvidence>>,
    checkout: &AutopilotCheckout,
    run: &Value,
    root: &str,
) -> CoreResult<Value> {
    let git = CheckoutGit {
        git: Rc::clone(&checkout.git),
    };
    evidence
        .lock()
        .unwrap()
        .publish_with(root, &checkout.evidence_directory, run, &git)
}

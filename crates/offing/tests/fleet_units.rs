use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use flate2::Compression;
use flate2::write::GzEncoder;
use offing::port::agent_drivers::command::CommandAgent;
use offing::port::agent_drivers::contract::AgentDriver;
use offing::port::agent_drivers::index::list_drivers_with;
use offing::port::agent_drivers::process::{run_process, truncate};
use offing::port::agent_drivers::vendors::{VendorDriver, VendorRuntime, accepts, invoke_for};
use offing::port::fleet::archive::fetch_archive_tree;
use offing::port::fleet::cache::{fleet_cache_key, read_fleet_cache, write_fleet_cache};
use offing::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use offing::port::fleet::index::{
    FleetDependencies, FleetInput, fleet_skip_reason, matches, needs_pinned_inputs, safe_findings,
    scan_fleet_with,
};
use offing::port::required::CoreResult;
use offing::types::{Finding, ScanResult};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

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
            "offing-fleet-unit-{prefix}-{}-{id}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn string(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn sha(text: &[u8]) -> String {
    format!("{:x}", Sha256::digest(text))
}

fn finding(path: &str, line: Option<f64>) -> Finding {
    Finding {
        id: format!("f:{path}"),
        rule_id: "nodejs.runtime.eol-18".into(),
        detector: "d".into(),
        title: format!("Problem in {path}"),
        summary: "s".into(),
        severity: serde_json::from_value(json!("high")).unwrap(),
        confidence: serde_json::from_value(json!("exact")).unwrap(),
        location: offing::types::SourceLocation {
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

#[test]
fn codeowners_groups_a_repository_file_and_reports_missing_owners() {
    let root = TempDir::new("owners");
    let result = json!({
        "root": root.string(),
        "findings": [
            json!(finding("package.json", Some(1.0))),
        ],
    });
    let missing = offing::port::codeowners::group_scan_by_owner(&result).unwrap();
    assert_eq!(missing["codeowners"], Value::Null);
    assert_eq!(missing["unowned"].as_array().unwrap().len(), 1);
    let text = offing::port::codeowners::render_owner_groups_text(&missing).unwrap();
    assert!(text.contains("CODEOWNERS: none found"));
    assert!(text.contains("Unowned (1)"));

    fs::create_dir_all(root.join(".github")).unwrap();
    fs::write(
        root.join(".github/CODEOWNERS"),
        "package.json @org/platform\n",
    )
    .unwrap();
    let grouped = offing::port::codeowners::group_scan_by_owner(&result).unwrap();
    assert_eq!(grouped["codeowners"], ".github/CODEOWNERS");
    assert_eq!(grouped["owners"][0]["owner"], "@org/platform");
    assert_eq!(grouped["unowned"].as_array().unwrap().len(), 0);
    let text = offing::port::codeowners::render_owner_groups_text(&grouped).unwrap();
    assert!(text.contains("@org/platform (1)"));
}

fn tar_header(name: &str, size: usize) -> [u8; 512] {
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    let size_text = format!("{size:011o}");
    header[124..135].copy_from_slice(size_text.as_bytes());
    header[156] = b'0';
    header
}

fn gzip_tar(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = Vec::new();
    for (name, data) in files {
        tar.extend_from_slice(&tar_header(name, data.len()));
        tar.extend_from_slice(data);
        let padding = (512 - (data.len() % 512)) % 512;
        tar.extend(std::iter::repeat_n(0u8, padding));
    }
    tar.extend(std::iter::repeat_n(0u8, 1024));
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&tar).unwrap();
    encoder.finish().unwrap()
}

#[test]
fn fleet_archive_extracts_only_declared_regular_paths_and_rejects_malformed_bodies() {
    let root = TempDir::new("archive");
    let selection = FleetSelection::new(vec!["package.json".into()], |path| {
        path.ends_with("package.json")
    });
    let error = fetch_archive_tree(None, &root.string(), &selection).unwrap_err();
    assert!(error.message.contains("no body"));
    let error = fetch_archive_tree(Some(b"invalid"), &root.string(), &selection).unwrap_err();
    assert!(error.message.contains("invalid or exceeds"));
    let bytes = gzip_tar(&[
        ("prefix/package.json", b"{\"name\":\"private\"}"),
        ("prefix/private.txt", b"private"),
        ("prefix/../../package.json", b"never materialize traversal"),
    ]);
    let written = fetch_archive_tree(Some(&bytes), &root.string(), &selection).unwrap();
    assert_eq!(written, bytes.len() as f64);
    let entries: Vec<String> = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec!["package.json"]);
    assert_eq!(
        fs::read_to_string(root.join("package.json")).unwrap(),
        "{\"name\":\"private\"}"
    );
    // Without the two end-of-archive blocks the entry loop reaches EOF and reports the missing marker.
    let missing = TempDir::new("archive-missing");
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(&tar_header("prefix/package.json", 2))
        .unwrap();
    encoder.write_all(b"{}").unwrap();
    encoder.write_all(&vec![0u8; 510]).unwrap();
    let without_marker = encoder.finish().unwrap();
    let error =
        fetch_archive_tree(Some(&without_marker), &missing.string(), &selection).unwrap_err();
    assert!(error.message.contains("missing its end marker"));
}

#[test]
fn fleet_cache_writes_and_reads_valid_findings_only() {
    let root = TempDir::new("cache");
    let cache = root.join("cache");
    let cache_text = cache.to_string_lossy().into_owned();
    let key = fleet_cache_key(&["0.1.9".into(), "2026.10.01".into()]).unwrap();
    let findings = vec![json!({"ruleId":"demo.eol","severity":"high","deadline":"2026-01-01"})];
    assert!(read_fleet_cache(&cache_text, &key).unwrap().is_none());
    write_fleet_cache(&cache_text, &key, &findings).unwrap();
    let cached = read_fleet_cache(&cache_text, &key).unwrap().unwrap();
    assert_eq!(cached, findings);
    assert!(
        !fs::read_to_string(cache.join(format!("{key}.json")))
            .unwrap()
            .is_empty()
    );
    fs::write(cache.join(format!("{key}.json")), "not json").unwrap();
    assert!(read_fleet_cache(&cache_text, &key).unwrap().is_none());
    fs::write(
        cache.join(format!("{key}.json")),
        json!([{"ruleId":"x","severity":"bogus"}]).to_string(),
    )
    .unwrap();
    assert!(read_fleet_cache(&cache_text, &key).unwrap().is_none());
}

#[derive(Default)]
struct TestDeps {
    observations: Mutex<Vec<String>>,
    progress: Mutex<Vec<Value>>,
    selection_patterns: Vec<String>,
    selection_includes: Vec<String>,
    campaign_error: bool,
}

impl FleetDependencies for TestDeps {
    fn base_selection(&self) -> CoreResult<FleetSelection> {
        let patterns = self.selection_patterns.clone();
        let includes = self.selection_includes.clone();
        Ok(FleetSelection::new(patterns, move |path| {
            includes.iter().any(|candidate| candidate == path)
        }))
    }

    fn campaign_input_paths(&self) -> CoreResult<Vec<String>> {
        if self.campaign_error {
            return Err(offing::port::required::JsError::error(
                "campaign seam failed",
            ));
        }
        Ok(vec!["config.json".into()])
    }

    fn on_progress(&self, event: &Value) {
        self.progress.lock().unwrap().push(event.clone());
    }

    fn scan_tree(&self, directory: &str, scanned_at: &str) -> CoreResult<ScanResult> {
        Ok(serde_json::from_value(json!({
            "schemaVersion": "offing.scan.v1",
            "root": directory,
            "scannedAt": scanned_at,
            "findings": [{
                "id": "demo.eol:package.json:1",
                "ruleId": "demo.eol",
                "detector": "demo",
                "title": "Demo",
                "summary": "s",
                "severity": "high",
                "confidence": "exact",
                "location": {"path": "package.json", "line": 1},
                "sources": [],
                "deadline": "2026-01-01"
            }],
            "diagnostics": []
        }))
        .unwrap())
    }

    fn observe_scan(
        &self,
        repository: &FleetRepository,
        commit: &str,
        report: &ScanResult,
    ) -> CoreResult<()> {
        self.observations.lock().unwrap().push(format!(
            "{}@{commit}@{}",
            repository.name, report.scanned_at
        ));
        Ok(())
    }

    fn policy_compliance(&self, _report: &ScanResult, options: &Value) -> CoreResult<Value> {
        assert_eq!(options["today"], "2026-11-27");
        assert!(
            options["repository"]
                .as_str()
                .is_some_and(|name| name.starts_with("example/"))
        );
        Ok(json!({
            "status": "compliant",
            "policy": "a".repeat(64),
            "violations": 0,
            "reason": null,
        }))
    }

    fn campaign_evidence(&self, _report: &ScanResult, day: &str) -> CoreResult<Value> {
        assert_eq!(day, "2026-11-27");
        Ok(json!({"runtimePins": [], "codemods": [], "checks": []}))
    }

    fn what_if_evidence(&self, _report: &ScanResult, _options: &Value) -> CoreResult<Value> {
        Ok(json!({"date": "2026-11-27", "targets": []}))
    }

    fn read_lineage_inputs(&self, _directory: &str) -> CoreResult<Value> {
        Ok(json!({"images": []}))
    }
    fn load_image_rules(&self) -> CoreResult<Vec<Value>> {
        Ok(Vec::new())
    }
    fn build_image_lineage(&self, _sources: &[Value], _rules: &[Value]) -> CoreResult<Value> {
        Ok(json!({"sources": [], "components": []}))
    }
    fn rollup(&self, entries: &[Value]) -> CoreResult<Value> {
        let findings: usize = entries
            .iter()
            .map(|entry| entry["report"]["findings"].as_array().map_or(0, Vec::len))
            .sum();
        let severities = json!({
            "info": 0,
            "low": 0,
            "medium": 0,
            "high": findings,
            "critical": 0,
        });
        let mut by_repository = Vec::new();
        for entry in entries {
            by_repository.push(json!({
                "name": entry["repository"],
                "findings": entry["report"]["findings"].as_array().map_or(0, Vec::len),
                "severities": severities,
                "deadlines": [],
            }));
        }
        Ok(json!({
            "schemaVersion": "offing.rollup.v1",
            "repositories": entries.len(),
            "findings": findings,
            "severities": severities,
            "byProduct": [],
            "byOwner": [],
            "byRepository": by_repository,
            "deadlines": [],
        }))
    }
}

struct ScanHost {
    origin: String,
    repos: Vec<FleetRepository>,
    heads: HashMap<String, String>,
    deny: Vec<String>,
    fetches: Mutex<Vec<Value>>,
}

impl FleetHost for ScanHost {
    fn origin(&self) -> &str {
        &self.origin
    }
    fn list_repositories(&self, _namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        Ok(self.repos.clone())
    }
    fn read_default_branch_head(
        &self,
        repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        self.heads
            .get(&repository.name)
            .cloned()
            .ok_or_else(|| FleetHostError::new("missing head"))
    }
    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        self.fetches.lock().unwrap().push(json!({
            "name": repository.name,
            "commit": commit,
            "patterns": selection.patterns,
            "package": selection.includes("package.json"),
            "policy": selection.includes(".offing.json"),
            "campaign": selection.includes("config.json"),
            "upgrade": selection.includes("vendor/modules.txt"),
        }));
        if self.deny.contains(&repository.name) {
            return Err(FleetHostError::new("Unavailable pin"));
        }
        fs::write(Path::new(directory).join("package.json"), "{}").unwrap();
        Ok(2.0)
    }
}

fn repo(name: &str) -> FleetRepository {
    FleetRepository {
        name: name.into(),
        default_branch: Some("main".into()),
        archived: false,
        fork: false,
        disabled: false,
        topics: Vec::new(),
    }
}

#[test]
fn fleet_scan_discovers_filters_caches_and_injects_evidence_boundaries() {
    let root = TempDir::new("scan");
    let cache = root.join("cache").to_string_lossy().into_owned();
    let commit = "4".repeat(40);
    let mut disabled = repo("example/disabled");
    disabled.disabled = true;
    let host = Arc::new(ScanHost {
        origin: "https://example.test".into(),
        repos: vec![repo("example/zeta"), repo("example/api"), disabled],
        heads: HashMap::from([
            ("example/api".into(), commit.clone()),
            ("example/zeta".into(), commit.clone()),
        ]),
        deny: vec!["example/disabled".into()],
        fetches: Mutex::new(Vec::new()),
    });
    let deps = Arc::new(TestDeps {
        observations: Mutex::new(Vec::new()),
        progress: Mutex::new(Vec::new()),
        selection_patterns: vec!["fixture".into()],
        selection_includes: vec!["package.json".into()],
        campaign_error: false,
    });
    let options = json!({
        "asOf": "2026-11-27",
        "cacheDirectory": cache,
        "observeScan": true,
        "policy": "org.json",
        "campaign": true,
        "whatIf": {"targets": [{"runtime": "nodejs", "version": "22"}], "asOf": "2026-11-27"},
        "imageLineage": true,
    });
    let report = scan_fleet_with(host.clone(), "example", Some(&options), deps.clone()).unwrap();
    assert_eq!(report["schemaVersion"], "offing.fleet.v1");
    let statuses: Vec<(&str, &str)> = report["repositoryStatus"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["name"].as_str().unwrap(),
                row["status"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        statuses,
        vec![
            ("example/api", "scanned"),
            ("example/disabled", "skipped"),
            ("example/zeta", "scanned")
        ]
    );
    assert_eq!(report["findings"], 2);
    assert_eq!(
        report["repositoryStatus"][0]["compliance"]["status"],
        "compliant"
    );
    assert_eq!(
        report["repositoryStatus"][0]["campaignEvidence"]["runtimePins"],
        json!([])
    );
    assert_eq!(
        report["repositoryStatus"][2]["whatIfEvidence"]["date"],
        "2026-11-27"
    );
    assert_eq!(report["imageLineage"]["components"], json!([]));
    assert_eq!(
        report["repositoryStatus"][1]["reason"],
        "Repository is disabled."
    );
    let fetches = host.fetches.lock().unwrap().clone();
    assert_eq!(fetches.len(), 2);
    let first_fetch = &fetches[0];
    assert_eq!(
        first_fetch["patterns"],
        json!([
            "fixture",
            "/.offing.json",
            "/.github/CODEOWNERS",
            "/CODEOWNERS",
            "/docs/CODEOWNERS",
            "/config.json",
            "/vendor/modules.txt"
        ])
    );
    assert_eq!(first_fetch["package"], true);
    assert_eq!(first_fetch["policy"], true);
    assert_eq!(first_fetch["campaign"], true);
    assert_eq!(first_fetch["upgrade"], true);
    let observations = deps.observations.lock().unwrap().clone();
    assert_eq!(observations.len(), 2);
    assert!(observations[0].ends_with("@2026-11-27T00:00:00.000Z"));

    // Evidence scans bypass the aggregate cache; an ordinary scan fills it and the next resumes from it.
    assert!(!root.join("cache").exists());
    let ordinary = json!({"asOf": "2026-11-27", "cacheDirectory": cache});
    let filled = scan_fleet_with(host.clone(), "example", Some(&ordinary), deps.clone()).unwrap();
    assert_eq!(
        filled["repositoryStatus"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["scanned", "skipped", "scanned"]
    );
    assert_eq!(host.fetches.lock().unwrap().len(), 4);
    let cached = scan_fleet_with(host.clone(), "example", Some(&ordinary), deps.clone()).unwrap();
    assert_eq!(
        cached["repositoryStatus"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["cached", "skipped", "cached"]
    );
    assert_eq!(host.fetches.lock().unwrap().len(), 4);
    let cache_files = fs::read_dir(root.join("cache")).unwrap().count();
    assert_eq!(cache_files, 2);
}

#[test]
fn fleet_scan_pins_failures_and_option_validation_and_progress() {
    let root = TempDir::new("pins");
    let cache = root.join("cache").to_string_lossy().into_owned();
    let commit = "4".repeat(40);
    let host = Arc::new(ScanHost {
        origin: "https://example.test".into(),
        repos: vec![repo("example/unused")],
        heads: HashMap::new(),
        deny: vec!["two/project".into()],
        fetches: Mutex::new(Vec::new()),
    });
    let deps = Arc::new(TestDeps {
        observations: Mutex::new(Vec::new()),
        progress: Mutex::new(Vec::new()),
        selection_patterns: vec![],
        selection_includes: vec![],
        campaign_error: false,
    });
    let options = json!({
        "pins": [
            {"repository": "one/project", "commit": commit},
            {"repository": "two/project", "commit": "5".repeat(40)},
        ],
        "asOf": "2026-11-27",
        "jobs": 1,
        "noCache": true,
        "cacheDirectory": cache,
        "observeScan": true,
    });
    let result = scan_fleet_with(host.clone(), "", Some(&options), deps.clone()).unwrap();
    let rows = result["repositoryStatus"].as_array().unwrap();
    assert_eq!(rows[0]["name"], "one/project");
    assert_eq!(rows[0]["commit"], commit);
    assert_eq!(rows[0]["status"], "scanned");
    assert_eq!(rows[1]["name"], "two/project");
    assert_eq!(rows[1]["status"], "failed");
    assert_eq!(rows[1]["reason"], "Unavailable pin");
    assert_eq!(deps.observations.lock().unwrap().len(), 1);

    let invalid_jobs = scan_fleet_with(
        host.clone(),
        "example",
        Some(&json!({"jobs": 0})),
        deps.clone(),
    )
    .unwrap_err();
    assert!(invalid_jobs.message.contains("between 1 and 16"));
    let invalid_date = scan_fleet_with(
        host.clone(),
        "example",
        Some(&json!({"asOf": "2026-02-30"})),
        deps.clone(),
    )
    .unwrap_err();
    assert!(invalid_date.message.contains("--as-of"));

    let filtered = scan_fleet_with(
        host.clone(),
        "example",
        Some(&json!({
            "asOf": "2026-11-27",
            "noCache": true,
            "repositories": ["unused"],
            "topics": ["backend"]
        })),
        deps,
    )
    .unwrap();
    assert_eq!(filtered["repositoryStatus"][0]["status"], "skipped");
    assert_eq!(
        filtered["repositoryStatus"][0]["reason"],
        "Repository did not match the topic filters."
    );
}

#[test]
fn fleet_selection_helpers_and_finding_sanitizing_match_the_baseline() {
    assert!(matches("example/deep/api", Some(&["api".to_owned()])));
    assert!(!matches("example/api", Some(&["/other".to_owned()])));
    assert!(needs_pinned_inputs(&json!({"forecast": {"gitlab": false}})));
    assert!(needs_pinned_inputs(&json!({"policy": null})));
    assert!(!needs_pinned_inputs(&json!({"jobs": 2})));
    let findings = safe_findings(&[
        json!({"ruleId": "nodejs.runtime.eol-18", "severity": "high", "deadline": "2025-04-30", "title": "private"}),
        json!({"ruleId": "Bad Rule!", "severity": "low", "deadline": "soon"}),
        json!({"ruleId": "other", "severity": "medium"}),
    ]);
    assert_eq!(
        findings,
        vec![
            json!({"ruleId": "nodejs.runtime.eol-18", "severity": "high", "deadline": "2025-04-30"}),
            json!({"ruleId": "other", "severity": "low"}),
            json!({"ruleId": "other", "severity": "medium"}),
        ]
    );
    let repo = repo("example/api");
    assert_eq!(
        fleet_skip_reason(&repo, &json!({"include": ["other/*"]}), false),
        Some("Repository did not match the name filters.".into())
    );
    let host = Arc::new(ScanHost {
        origin: "https://example.test".into(),
        repos: vec![],
        heads: HashMap::new(),
        deny: vec![],
        fetches: Mutex::new(Vec::new()),
    });
    let fetched = offing::port::fleet::index::fleet_inputs(
        host.as_ref(),
        "example",
        Some(&[("one/project".into(), None, "4".repeat(40))]),
    )
    .unwrap();
    assert_eq!(
        fetched,
        vec![FleetInput {
            repo: FleetRepository {
                name: "one/project".into(),
                default_branch: None,
                archived: false,
                fork: false,
                disabled: false,
                topics: Vec::new(),
            },
            pin: Some("4".repeat(40)),
        }]
    );
}

#[test]
fn ci_adoption_files_read_write_refuse_stale_and_unsafe_edits() {
    use offing::port::ci_adoption::files::{inspect_path, read_adoption_file, write_workflow_edit};
    let root = TempDir::new("adoption");
    assert_eq!(
        read_adoption_file(&root.string(), "missing.txt").unwrap(),
        None
    );
    assert_eq!(
        inspect_path(&root.string(), "../outside", false)
            .unwrap_err()
            .message,
        "Unsafe repository path."
    );
    let path = ".github/workflows/ci.yml";
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(root.join(path), "on: push\n").unwrap();
    assert_eq!(
        read_adoption_file(&root.string(), path).unwrap().as_deref(),
        Some("on: push\n")
    );
    let edit = json!({
        "path": path,
        "before": "on: push\n",
        "after": "name: CI\non: push\n"
    });
    write_workflow_edit(&root.string(), &edit).unwrap();
    assert_eq!(
        fs::read_to_string(root.join(path)).unwrap(),
        "name: CI\non: push\n"
    );
    let stale = json!({
        "path": path,
        "before": "on: push\n",
        "after": "name: changed\n"
    });
    assert!(
        write_workflow_edit(&root.string(), &stale)
            .unwrap_err()
            .message
            .contains("Managed file changed")
    );
    assert_eq!(
        fs::read_to_string(root.join(path)).unwrap(),
        "name: CI\non: push\n"
    );
    let remove = json!({
        "path": path,
        "before": "name: CI\non: push\n",
        "after": null
    });
    write_workflow_edit(&root.string(), &remove).unwrap();
    assert!(!root.join(path).exists());
    let create = json!({
        "path": "nested/new.txt",
        "before": null,
        "after": "created\n"
    });
    write_workflow_edit(&root.string(), &create).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("nested/new.txt")).unwrap(),
        "created\n"
    );
    let big = "x".repeat(1024 * 1024 + 1);
    let oversized = json!({"path": "big.txt", "before": null, "after": big});
    assert!(
        write_workflow_edit(&root.string(), &oversized)
            .unwrap_err()
            .message
            .contains("size limit")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = TempDir::new("outside");
        fs::write(outside.join("target.txt"), "safe").unwrap();
        symlink(outside.join("target.txt"), root.join("link.txt")).unwrap();
        assert!(
            read_adoption_file(&root.string(), "link.txt")
                .unwrap_err()
                .message
                .contains("without symbolic links")
        );
    }
}

#[test]
fn agent_command_driver_uses_injected_process_and_result_files() {
    let root = TempDir::new("command");
    let worktree = root.join("checkout");
    fs::create_dir_all(&worktree).unwrap();
    fs::write(worktree.join("a.txt"), "before").unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_runner = seen.clone();
    let runner: Arc<offing::port::agent_drivers::command::ProcessRunner> =
        Arc::new(move |command, options| {
            seen_runner.lock().unwrap().push(options.clone());
            assert_eq!(command, "fake");
            let env = &options["env"];
            let prompt = fs::read_to_string(env["OFFING_PROMPT_FILE"].as_str().unwrap()).unwrap();
            assert_eq!(prompt, "hello");
            assert_eq!(env["OFFING_ALLOWED_PATHS"], "[\"a.txt\"]");
            assert_eq!(env["OFFING_TIMEOUT_SECONDS"], "5");
            Ok(json!({
                "exitCode": 0,
                "signal": null,
                "stdout": "out",
                "stderr": "err",
                "timedOut": false
            }))
        });
    let driver =
        CommandAgent::create_with(&json!({"command": "fake", "name": "command"}), Some(runner));
    assert!(driver.detect().unwrap());
    assert_eq!(driver.version().unwrap(), None);
    let input = json!({
        "prompt": "hello",
        "worktreePath": worktree.to_string_lossy(),
        "timeoutMs": 4500,
        "allowedPaths": ["a.txt"]
    });
    let output = driver.run(&input).unwrap();
    assert_eq!(output["stdout"], "out");
    assert_eq!(output["result"]["status"], "completed");
    assert_eq!(output["result"]["driver"]["name"], "command");

    let result_runner: Arc<offing::port::agent_drivers::command::ProcessRunner> =
        Arc::new(|_, options| {
            let env = &options["env"];
            let result_file = env["OFFING_RESULT_FILE"].as_str().unwrap();
            fs::write(
                result_file,
                json!({
                    "schemaVersion": "offing.agent-run.v1",
                    "status": "completed",
                    "summary": "Agent finished.",
                    "filesTouched": [],
                    "turns": null,
                    "usage": {"inputTokens": null, "outputTokens": null, "costUsd": null},
                    "driver": {"name": "command", "version": null}
                })
                .to_string(),
            )
            .unwrap();
            Ok(json!({
                "exitCode": 0,
                "signal": null,
                "stdout": "",
                "stderr": "",
                "timedOut": false
            }))
        });
    let requiring = CommandAgent::create_with(
        &json!({"command": "fake", "requireResult": true}),
        Some(result_runner),
    );
    let parsed = requiring.run(&input).unwrap();
    assert_eq!(parsed["result"]["status"], "completed");
    let missing_runner: Arc<offing::port::agent_drivers::command::ProcessRunner> =
        Arc::new(|_, _| {
            Ok(json!({
                "exitCode": 0,
                "signal": null,
                "stdout": "",
                "stderr": "",
                "timedOut": false
            }))
        });
    let missing = CommandAgent::create_with(
        &json!({"command": "fake", "requireResult": true}),
        Some(missing_runner),
    );
    let error = missing.run(&input).unwrap_err();
    assert!(error.message.contains("result.json"));
}

#[test]
fn vendor_drivers_pin_versions_scope_and_arguments_with_injected_processes() {
    assert!(accepts("claude", "2.1.330"));
    assert!(!accepts("claude", "2.1.329"));
    assert!(accepts("codex", "0.171.0-alpha.13.2"));
    assert!(accepts("gemini", "0.71.1"));
    assert!(accepts("aider", "0.86.2"));
    assert!(!accepts("aider", "0.86.1"));
    let claude = invoke_for(
        "claude",
        "/tmp/prompt.md",
        "prompt",
        &json!({"worktreePath": "/w", "model": "opus", "maxCostUsd": 0.5}),
    )
    .unwrap()
    .unwrap();
    let args = claude["args"].as_array().unwrap();
    assert!(args.contains(&json!("--restricted")));
    assert!(args.contains(&json!("--model")));
    assert!(args.contains(&json!("opus")));
    assert!(args.contains(&json!("--max-budget-usd")));
    assert!(args.contains(&json!("0.5")));
    assert_eq!(claude["input"], "prompt");
    let gemini = invoke_for(
        "gemini",
        "/tmp/prompt.md",
        "prompt",
        &json!({"worktreePath":"/w"}),
    )
    .unwrap()
    .unwrap();
    assert_eq!(gemini["env"]["SEATBELT_PROFILE"], "permissive-closed");
    let aider = invoke_for(
        "aider",
        "/tmp/dir/prompt.md",
        "prompt",
        &json!({"worktreePath":"/w","allowedPaths":["a.txt","b.txt"]}),
    )
    .unwrap()
    .unwrap();
    let aider_args: Vec<&str> = aider["args"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(aider_args.contains(&"--no-auto-commits"));
    assert!(aider_args.contains(&"--file"));
    assert!(aider_args.contains(&"a.txt"));
    let expected_history = Path::new("/tmp/dir/prompt.md")
        .parent()
        .unwrap()
        .join("input-history")
        .to_string_lossy()
        .into_owned();
    assert!(aider_args.contains(&expected_history.as_str()));

    let root = TempDir::new("vendor");
    let worktree = root.join("checkout");
    fs::create_dir_all(&worktree).unwrap();
    fs::write(worktree.join("example.txt"), "before").unwrap();
    let captured_args = Arc::new(Mutex::new(Vec::new()));
    let captured = captured_args.clone();
    let runtime = VendorRuntime {
        version_of: Arc::new(|binary| {
            assert_eq!(binary, "codex");
            Ok(Some("0.171.0-alpha.13.2".into()))
        }),
        run_process: Arc::new(move |binary, args, options| {
            assert_eq!(binary, "codex");
            captured.lock().unwrap().push(args.to_vec());
            let env = &options["env"];
            let prompt = fs::read_to_string(env["OFFING_PROMPT_FILE"].as_str().unwrap()).unwrap();
            assert_eq!(prompt, "prompt");
            Ok(json!({
                "exitCode": 0,
                "signal": null,
                "stdout": "{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":5,\"output_tokens\":8}}\n",
                "stderr": "",
                "timedOut": false
            }))
        }),
        changed_files: Arc::new(|_| Ok(vec!["example.txt".into()])),
    };
    let driver = VendorDriver::new("codex", runtime).unwrap();
    assert!(driver.detect().unwrap());
    let input = json!({
        "prompt": "prompt",
        "worktreePath": worktree.to_string_lossy(),
        "timeoutMs": 5000,
        "allowedPaths": ["example.txt"]
    });
    let output = driver.run(&input).unwrap();
    assert_eq!(output["exitCode"], 0);
    assert_eq!(
        output["result"]["usage"],
        json!({"inputTokens":5,"outputTokens":8,"costUsd":null})
    );
    assert_eq!(output["result"]["turns"], 1);
    assert_eq!(output["result"]["filesTouched"], json!(["example.txt"]));
    assert_eq!(output["result"]["driver"]["version"], "0.171.0-alpha.13.2");
    assert!(
        captured_args.lock().unwrap()[0]
            .iter()
            .any(|arg| arg == "workspace-write")
    );
    let denied = driver
        .run(&json!({
            "prompt": "prompt",
            "worktreePath": worktree.to_string_lossy(),
            "timeoutMs": 5000,
            "allowedPaths": []
        }))
        .unwrap();
    assert_eq!(denied["result"]["status"], "blocked");
    assert_eq!(denied["exitCode"], 1);

    fs::create_dir_all(worktree.join(".codex")).unwrap();
    let refused = driver.run(&input).unwrap_err();
    assert!(
        refused
            .message
            .contains("refused repository configuration at .codex")
    );

    let bad_runtime = VendorRuntime {
        version_of: Arc::new(|_| Ok(Some("7.0.0".into()))),
        run_process: Arc::new(|_, _, _| Ok(json!({}))),
        changed_files: Arc::new(|_| Ok(vec![])),
    };
    let bad = VendorDriver::new("codex", bad_runtime).unwrap();
    let error = bad.run(&input).unwrap_err();
    assert!(error.message.contains("supported versions"));

    let drivers = vec![
        VendorDriver::new(
            "codex",
            VendorRuntime {
                version_of: Arc::new(|_| Ok(Some("1.2.3".into()))),
                run_process: Arc::new(|_, _, _| Ok(json!({}))),
                changed_files: Arc::new(|_| Ok(vec![])),
            },
        )
        .unwrap(),
    ];
    assert_eq!(
        list_drivers_with(&drivers).unwrap(),
        vec!["command\tuser supplied", "replay\t1", "codex\t1.2.3"]
    );
}

#[test]
fn process_timeout_truncate_and_shell_boundaries() {
    let long = "a".repeat(9000);
    let truncated = truncate(&long).unwrap();
    assert!(truncated.ends_with("\n… (output truncated)"));
    assert!(truncated.starts_with(&"a".repeat(8000)));
    assert!(!truncated.starts_with(&"a".repeat(8001)));
    let output = run_process(
        "git",
        &["--version".to_owned()],
        &json!({"cwd": std::env::temp_dir().to_string_lossy(), "timeoutMs": 5000}),
        false,
    )
    .unwrap();
    assert_eq!(output["exitCode"], 0);
    assert!(
        output["stdout"]
            .as_str()
            .is_some_and(|text| text.starts_with("git version"))
    );
    #[cfg(unix)]
    {
        let output = run_process(
            "printf hello",
            &[],
            &json!({"cwd": std::env::temp_dir().to_string_lossy(), "timeoutMs": 5000}),
            true,
        )
        .unwrap();
        assert_eq!(output["stdout"], "hello");
        let timed = run_process(
            "sleep 5",
            &[],
            &json!({"cwd": std::env::temp_dir().to_string_lossy(), "timeoutMs": 50}),
            true,
        )
        .unwrap();
        assert_eq!(timed["timedOut"], true);
    }
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            root.join("unused-gitconfig").to_string_lossy().into_owned(),
        )
        .env("GIT_AUTHOR_NAME", "Proof fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Proof fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_AUTHOR_DATE", "2025-01-01T12:00:00Z")
        .env("GIT_COMMITTER_DATE", "2025-01-01T12:00:00Z")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn proof_fixture(base: &str, head: &str, stdout_sha: &str, stderr_sha: &str) -> Value {
    json!({
        "schemaVersion": "offing.proof.v1",
        "outcome": "done",
        "range": {"base": base, "head": head},
        "verify": {
            "schemaVersion": "offing.verify-result.v1",
            "before": {"commit": base, "offingVersion": "fixture", "ebbDataVersion": "fixture"},
            "after": {"commit": head, "offingVersion": "fixture", "ebbDataVersion": "fixture"},
            "counts": {"resolved": 0, "remaining": 0, "introduced": 0},
            "resolved": [],
            "remaining": [],
            "introduced": [],
            "verdict": "passed",
            "commands": [{
                "command": "fixture test",
                "purpose": "Exercise verification",
                "status": "passed",
                "exitCode": 0,
                "logSha256": stdout_sha
            }]
        },
        "testRuns": [{
            "schemaVersion": "offing.test-run.v1",
            "command": ["fixture", "test"],
            "attempts": [{
                "exitCode": 0,
                "durationMs": 20,
                "status": "passed",
                "totals": {"tests": 1, "passed": 1, "failed": 0, "skipped": 0},
                "failures": [],
                "logs": {
                    "stdout": {"sha256": stdout_sha, "tail": ""},
                    "stderr": {"sha256": stderr_sha, "tail": ""}
                }
            }],
            "flaky": []
        }],
        "agentRuns": [{
            "schemaVersion": "offing.agent-run.v1",
            "status": "completed",
            "summary": "Synthetic driver result",
            "filesTouched": ["edit.txt"],
            "turns": 1,
            "usage": {"inputTokens": null, "outputTokens": null, "costUsd": null},
            "driver": {"name": "fixture", "version": null}
        }],
        "diff": {"added": 1, "changed": 1, "deleted": 1},
        "budget": {"elapsedMs": 30, "costUsd": null},
        "tools": {"offing": "fixture", "git": "fixture"}
    })
}

#[test]
fn proof_verify_checks_git_range_sidecars_and_rejects_tampering() {
    let root = TempDir::new("proof");
    let repo = root.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(
        &repo,
        &[
            "init",
            "-q",
            "--template=",
            "--initial-branch=fixture",
            "--object-format=sha1",
        ],
    );
    fs::write(repo.join("edit.txt"), "before\n").unwrap();
    fs::write(repo.join("remove.txt"), "remove\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "before"],
    );
    let base = git(&repo, &["rev-parse", "HEAD"]);
    fs::remove_file(repo.join("remove.txt")).unwrap();
    fs::write(repo.join("edit.txt"), "after\n").unwrap();
    fs::write(repo.join("add.txt"), "new\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "after"],
    );
    let head = git(&repo, &["rev-parse", "HEAD"]);

    let stdout = "synthetic passing test\n";
    let stderr = "";
    let proof = proof_fixture(
        &base,
        &head,
        &sha(stdout.as_bytes()),
        &sha(stderr.as_bytes()),
    );
    let folder = root.join("valid");
    fs::create_dir_all(&folder).unwrap();
    let proof_file = folder.join("offing-proof.json");
    fs::write(&proof_file, serde_json::to_string_pretty(&proof).unwrap()).unwrap();
    fs::write(
        folder.join(format!("offing-log-{}.txt", sha(stdout.as_bytes()))),
        stdout,
    )
    .unwrap();
    fs::write(
        folder.join(format!("offing-log-{}.txt", sha(stderr.as_bytes()))),
        stderr,
    )
    .unwrap();
    let repo_text = repo.to_string_lossy().into_owned();
    let proof_text = proof_file.to_string_lossy().into_owned();
    offing::port::proof::check::verify_proof(&proof_text, &repo_text).unwrap();

    fs::write(
        folder.join(format!("offing-log-{}.txt", sha(stdout.as_bytes()))),
        "altered fixture log\n",
    )
    .unwrap();
    let error = offing::port::proof::check::verify_proof(&proof_text, &repo_text).unwrap_err();
    assert_eq!(
        error.message,
        "Log SHA-256 disagrees for test run 1 attempt 1 stdout."
    );
    fs::write(
        folder.join(format!("offing-log-{}.txt", sha(stdout.as_bytes()))),
        stdout,
    )
    .unwrap();
    let mut wrong_diff = proof.clone();
    wrong_diff["diff"]["added"] = json!(2);
    fs::write(
        &proof_file,
        serde_json::to_string_pretty(&wrong_diff).unwrap(),
    )
    .unwrap();
    let error = offing::port::proof::check::verify_proof(&proof_text, &repo_text).unwrap_err();
    assert_eq!(
        error.message,
        "Proof diff added path count disagrees with Git."
    );

    let run = json!({
        "schemaVersion": "offing.autopilot-run.v1",
        "mode": "prepare",
        "state": "done",
        "transitions": ["scan", "plan", "baseline-tests", "codemods", "agent-turn", "tests", "verify", "done"],
        "checkout": {"id": "Fixtur", "branch": "offing/autopilot/Fixtur", "baseCommit": base}
    });
    let test_run = json!({
        "schemaVersion": "offing.test-run.v1",
        "command": ["fixture", "test"],
        "attempts": [{
            "exitCode": 0,
            "durationMs": 20,
            "status": "passed",
            "totals": {"tests": 1, "passed": 1, "failed": 0, "skipped": 0},
            "failures": [],
            "logs": {
                "stdout": {"sha256": sha(stdout.as_bytes()), "tail": ""},
                "stderr": {"sha256": sha(stderr.as_bytes()), "tail": ""}
            }
        }],
        "flaky": []
    });
    let mut verify = proof["verify"].clone();
    verify["commands"] = json!([{
        "command": "fixture test",
        "purpose": "Checked",
        "status": "not-run",
        "exitCode": null,
        "logSha256": null
    }]);
    let evidence = json!({
        "repo": repo_text,
        "verify": verify,
        "testRuns": [test_run],
        "agentRuns": proof["agentRuns"],
        "budget": {"elapsedMs": 30, "costUsd": null},
        "tools": {"offing": "fixture", "git": "fixture"},
        "commandResults": [{"commandIndex": 0, "testRunIndex": 0}]
    });
    let logs = HashMap::from([
        (sha(stdout.as_bytes()), stdout.to_owned()),
        (sha(stderr.as_bytes()), stderr.to_owned()),
    ]);
    let built = offing::port::proof::build::build_autopilot_proof(&run, &evidence, &logs).unwrap();
    let proof_value = &built["proof"];
    assert_eq!(proof_value["verify"]["commands"][0]["status"], "passed");
    let combined = format!("[stdout]\n{stdout}\n[stderr]\n{stderr}");
    assert_eq!(
        proof_value["verify"]["commands"][0]["logSha256"],
        sha(combined.as_bytes())
    );
    assert_eq!(
        built["logs"][sha(combined.as_bytes()).as_str()],
        combined.clone()
    );

    let mut dry = run.clone();
    dry["mode"] = json!("dry-run");
    let error =
        offing::port::proof::build::build_autopilot_proof(&dry, &evidence, &logs).unwrap_err();
    assert!(error.message.contains("dry run cannot provide checkout"));
    let error = offing::port::proof::build::build_autopilot_proof(&run, &evidence, &HashMap::new())
        .unwrap_err();
    assert!(error.message.contains("source log"));
}

#[test]
fn campaign_document_reads_yaml_and_enforces_history_and_publication_rules() {
    let root = TempDir::new("campaign");
    let yaml = root.join("campaign.yml");
    fs::write(
        &yaml,
        "schemaVersion: offing.campaign.v1\nid: node-upgrade\nasOf: 2026-11-27\nselect:\n  ruleId: nodejs.runtime.eol-18\nbatching:\n  size: 2\n  concurrency: 1\n  minGapMinutes: 10\n  maxFailureRate: 0.25\n",
    )
    .unwrap();
    let campaign =
        offing::port::campaign::document::read_campaign(&yaml.to_string_lossy()).unwrap();
    assert_eq!(campaign["id"], "node-upgrade");
    let alias = root.join("alias.yml");
    fs::write(&alias, "id: &identity example\nschemaVersion: *identity\n").unwrap();
    let error =
        offing::port::campaign::document::read_campaign(&alias.to_string_lossy()).unwrap_err();
    assert!(error.message.contains("without aliases"));
    let missing = offing::port::campaign::document::read_campaign_state(
        &root.join("missing.json").to_string_lossy(),
    )
    .unwrap_err();
    assert!(missing.message.contains("readable, regular"));

    let state = json!({
        "schemaVersion": "offing.campaign-state.v1",
        "id": "node-upgrade",
        "asOf": "2026-11-27",
        "batching": {"size": 2, "concurrency": 1, "minGapMinutes": 10, "maxFailureRate": 0.25},
        "repositories": [{
            "host": "https://github.com",
            "name": "example/service",
            "commit": "a".repeat(40),
            "batch": 1,
            "owners": ["@example/platform"],
            "deadline": null,
            "codemods": null,
            "checks": null,
            "status": "review",
            "transitions": [
                {"from": "queued", "to": "running", "at": "2026-11-27T12:00:00.000Z"},
                {"from": "running", "to": "verified", "at": "2026-11-27T12:01:00.000Z"},
                {"from": "verified", "to": "review", "at": "2026-11-27T12:02:00.000Z"}
            ]
        }],
        "omissions": []
    });
    let state_path = root.join("state.json");
    fs::write(&state_path, state.to_string()).unwrap();
    let parsed =
        offing::port::campaign::document::read_campaign_state(&state_path.to_string_lossy())
            .unwrap();
    assert_eq!(parsed["repositories"][0]["status"], "review");
    let mut discontinuous = state.clone();
    discontinuous["repositories"][0]["transitions"] =
        json!([{"from": "review", "to": "merged", "at": "2026-11-27T12:00:00.000Z"}]);
    fs::write(&state_path, discontinuous.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&state_path.to_string_lossy())
            .unwrap_err();
    assert!(error.message.contains("discontinuous"));
    let mut bad_batch = state.clone();
    bad_batch["repositories"][0]["batch"] = json!(2);
    fs::write(&state_path, bad_batch.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&state_path.to_string_lossy())
            .unwrap_err();
    assert!(error.message.contains("inconsistent batch"));
    let mut repeated = state.clone();
    let row = repeated["repositories"][0].clone();
    repeated["repositories"] = json!([row.clone(), row]);
    fs::write(&state_path, repeated.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&state_path.to_string_lossy())
            .unwrap_err();
    assert!(error.message.contains("repeats a repository"));
    let mut publication = state.clone();
    publication["repositories"][0]["publication"] = json!({
        "branch": format!("offing-campaign/{}", "e".repeat(32)),
        "baseBranch": "main",
        "head": "b".repeat(40),
        "actorId": 1,
        "bodySha256": "c".repeat(64),
        "proofSha256": "d".repeat(64)
    });
    fs::write(&state_path, publication.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&state_path.to_string_lossy())
            .unwrap_err();
    assert!(error.message.contains("publication branch"));
}

#[test]
fn remote_scan_detects_repository_names_and_keeps_deferred_selection_visible() {
    use offing::port::commands::internal::remote_scan::{
        detector_selection, detector_selection_with, is_remote_repository,
    };
    let root = TempDir::new("remote");
    assert!(is_remote_repository("owner/repo"));
    assert!(!is_remote_repository("owner/repo."));
    assert!(!is_remote_repository("not a repo/name"));
    let previous = std::env::current_dir().unwrap();
    std::env::set_current_dir(root.path()).unwrap();
    fs::create_dir_all(root.join("owner")).unwrap();
    fs::create_dir_all(root.join("owner/repo")).unwrap();
    assert!(!is_remote_repository("owner/repo"));
    std::env::set_current_dir(previous).unwrap();
    assert!(
        detector_selection()
            .unwrap_err()
            .message
            .contains("deferred")
    );
    let base = FleetSelection::new(vec!["fixture".into()], |path| path == "package.json");
    let selection = detector_selection_with(&base);
    assert_eq!(selection.patterns[0], "fixture");
    assert!(selection.patterns.contains(&"/CODEOWNERS".to_owned()));
    assert!(selection.includes("package.json"));
    assert!(selection.includes("CODEOWNERS"));
    assert!(!selection.includes("other.txt"));
}

struct PolicyFetchHost {
    files: HashMap<String, String>,
    calls: Mutex<Vec<Value>>,
}

impl FleetHost for PolicyFetchHost {
    fn origin(&self) -> &str {
        "https://github.com"
    }
    fn list_repositories(&self, _namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        Err(FleetHostError::new("not used"))
    }
    fn read_default_branch_head(
        &self,
        _repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        Err(FleetHostError::new("not used"))
    }
    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        self.calls.lock().unwrap().push(json!({
            "name": repository.name,
            "commit": commit,
            "patterns": selection.patterns,
        }));
        let mut bytes = 0usize;
        for (path, contents) in &self.files {
            if !selection.includes(path) {
                continue;
            }
            let destination = Path::new(directory).join(path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&destination, contents).unwrap();
            bytes += contents.len();
        }
        Ok(bytes as f64)
    }
}

#[test]
fn remote_policy_resolves_commits_and_reads_pinned_policy_files() {
    use offing::port::fleet::http::{HttpResponse, Redirect};
    use offing::port::fleet_policy::reference::parse_policy_reference;
    use offing::port::fleet_policy::remote::{fetch_remote_policy, read_at_commit, resolve_commit};
    let commit = "a".repeat(40);
    let reference = parse_policy_reference(&format!(
        "github:example/policy/config/offing.json@{commit}"
    ))
    .unwrap()
    .unwrap();
    assert_eq!(reference.repository, "example/policy");
    assert_eq!(reference.path, "config/offing.json");
    let host = PolicyFetchHost {
        files: HashMap::from([(
            "config/offing.json".to_owned(),
            "{\"policy\":true}".to_owned(),
        )]),
        calls: Mutex::new(Vec::new()),
    };
    let text = read_at_commit(&host, &reference, &commit).unwrap();
    assert_eq!(text, "{\"policy\":true}");
    let calls = host.calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["name"], "example/policy");
    assert_eq!(calls[0]["commit"], commit);
    assert_eq!(calls[0]["patterns"], json!(["/config/offing.json"]));

    let snapshot = fetch_remote_policy(
        &reference,
        None,
        &json!({"GITHUB_TOKEN": "token"}),
        Some(&host),
    )
    .unwrap();
    assert_eq!(snapshot["commit"], commit);
    assert_eq!(snapshot["text"], "{\"policy\":true}");

    let missing_reference =
        parse_policy_reference(&format!("github:example/policy/absent.json@{commit}"))
            .unwrap()
            .unwrap();
    let error = fetch_remote_policy(
        &missing_reference,
        None,
        &json!({"GITHUB_TOKEN": "token"}),
        Some(&PolicyFetchHost {
            files: HashMap::new(),
            calls: Mutex::new(Vec::new()),
        }),
    )
    .unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert_eq!(
        error.message,
        "Policy file absent.json is missing or exceeds the size limit."
    );

    let branch_reference = parse_policy_reference("gitlab:group/sub/project@main")
        .unwrap()
        .unwrap();
    assert_eq!(branch_reference.repository, "group/sub/project");
    assert_eq!(branch_reference.path, ".offing-policy.json");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_transport = seen.clone();
    let response_commit = commit.clone();
    let transport: Arc<offing::port::fleet::http::Transport> =
        Arc::new(move |url, headers, redirect| {
            seen_transport.lock().unwrap().push(json!({
                "url": url,
                "headers": headers,
                "redirect": matches!(redirect, Redirect::Error),
            }));
            Ok(HttpResponse::new(200).body(format!("{{\"id\":\"{response_commit}\"}}")))
        });
    let resolved = resolve_commit(
        &branch_reference,
        Some(transport),
        Some(Arc::new(|_| {})),
        Some(Arc::new(|| 1_700_000_000_000.0)),
        Some("secret"),
    )
    .unwrap();
    assert_eq!(resolved, commit);
    let calls = seen.lock().unwrap().clone();
    assert_eq!(
        calls[0]["url"],
        "https://gitlab.com/api/v4/projects/group%2Fsub%2Fproject/repository/commits/main"
    );
    assert!(calls[0]["redirect"].as_bool().unwrap());
    let headers = calls[0]["headers"].as_array().unwrap();
    assert!(
        headers
            .iter()
            .any(|header| header[0] == "PRIVATE-TOKEN" && header[1] == "secret")
    );

    let bad_transport: Arc<offing::port::fleet::http::Transport> =
        Arc::new(|_, _, _| Ok(HttpResponse::new(200).body("{\"sha\":\"short\"}")));
    let github_reference = parse_policy_reference("github:example/policy@main")
        .unwrap()
        .unwrap();
    let error = resolve_commit(
        &github_reference,
        Some(bad_transport),
        Some(Arc::new(|_| {})),
        Some(Arc::new(|| 0.0)),
        None,
    )
    .unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert_eq!(error.message, "Policy host did not return a valid commit.");
}

#[test]
fn cooldown_uses_repository_config_and_release_windows() {
    use offing::port::cooldown::{
        cooldown_days, cooldown_note, cooldown_reason, line_release_date, undated_reason,
        unpicked_reason,
    };
    let root = TempDir::new("cooldown");
    assert_eq!(cooldown_days(&root.string()).unwrap(), 0.0);
    fs::write(
        root.join(".offing.json"),
        json!({"cooldown": 30}).to_string(),
    )
    .unwrap();
    assert_eq!(cooldown_days(&root.string()).unwrap(), 30.0);
    assert_eq!(
        cooldown_reason("Python 3.14", Some("2025-10-07"), "2025-10-10", 30.0).unwrap(),
        Some(
            "Python 3.14 is not selected: it was released on 2025-10-07, less than 30 days before 2025-10-10 (cooldown)."
                .to_owned()
        )
    );
    assert_eq!(
        cooldown_reason("Python 3.14", Some("2025-10-07"), "2025-11-06", 30.0).unwrap(),
        None
    );
    assert_eq!(
        cooldown_reason("Python 3.14", None, "2025-10-10", 30.0).unwrap(),
        Some(
            "Python 3.14 is not selected: Ebb records no release date for it (cooldown: 30 days)."
                .to_owned()
        )
    );
    assert_eq!(
        cooldown_reason("Python 3.14", Some("2025-10-07"), "2025-10-10", 0.0).unwrap(),
        None
    );
    assert_eq!(
        undated_reason(&root.string(), "Go 1.20").unwrap(),
        Some(
            "Go 1.20 is not selected: Ebb records no release date for it (cooldown: 30 days)."
                .into()
        )
    );
    assert_eq!(
        unpicked_reason(&root.string(), "Go 1.20").unwrap(),
        Some(
            "Go 1.20 is not selected: Offing cannot check its release date (cooldown: 30 days)."
                .to_owned()
        )
    );
    assert_eq!(
        cooldown_note(30.0, "2025-11-06").unwrap(),
        "Cooldown: every version this change selects has an Ebb release date at least 30 days before 2025-11-06."
    );
    assert_eq!(line_release_date("go", "1.20", "2025-10-10").unwrap(), None);
    let missing = TempDir::new("cooldown-invalid");
    fs::write(missing.join(".offing.json"), "{\"cooldown\": -1}").unwrap();
    let error = cooldown_days(&missing.string()).unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert!(error.message.contains("Invalid cooldown"));
}

#[test]
fn fleet_forecast_input_reads_json_and_normalizes_previous_reports() {
    use offing::port::fleet_forecast::input::{
        parse_forecast_recording, read_forecast_json, read_previous_forecast,
    };
    let root = TempDir::new("forecast-input");
    let missing = root.join("missing.json");
    let error = read_forecast_json(&missing.to_string_lossy()).unwrap_err();
    assert!(error.message.starts_with("Cannot read forecast JSON from "));
    assert!(error.message.ends_with("missing.json\"."));

    let buckets = json!([
        {
            "months": 3,
            "until": "2026-04-02",
            "items": [{
                "ruleId": "r",
                "location": {"path": "a", "line": 1},
                "deadline": "2026-02-01",
                "owners": ["b", "a", "a"],
                "host": "https://github.com",
                "repository": "a/b"
            }]
        },
        {"months": 6, "until": "2026-07-02", "items": []},
        {"months": 12, "until": "2027-01-02", "items": []}
    ]);
    let source = json!({
        "schemaVersion": "offing.fleet-forecast.v1",
        "today": "2026-01-02",
        "repositoryCount": 1,
        "unavailable": [{"host": "https://github.com", "repository": "a/b"}],
        "coverage": {"classified": 1, "noData": 0, "share": 0},
        "byOwner": [{
            "name": "@x",
            "coverage": {"classified": 1, "noData": 0, "share": 0},
            "buckets": buckets
        }],
        "byRepository": [{
            "name": "a/b",
            "coverage": {"classified": 1, "noData": 0, "share": 0},
            "buckets": buckets,
            "host": "https://github.com"
        }]
    });
    let file = root.join("previous.json");
    fs::write(&file, velella_ebb::validate::js::stringify(&source, 0)).unwrap();
    let previous = read_previous_forecast(&file.to_string_lossy()).unwrap();
    assert_eq!(previous["repositoryCount"], 1);
    assert_eq!(previous["byRepository"][0]["host"], "https://github.com");
    let item = &previous["byOwner"][0]["buckets"][0]["items"][0];
    assert_eq!(item["owners"], json!(["b", "a", "a"]));
    let keys: Vec<&str> = item
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "ruleId",
            "location",
            "deadline",
            "owners",
            "host",
            "repository"
        ]
    );

    fs::write(&file, "{\"schemaVersion\":\"bad\"}").unwrap();
    let error = read_previous_forecast(&file.to_string_lossy()).unwrap_err();
    assert_eq!(
        error.message,
        "The previous file must be an offing.fleet-forecast.v1 report."
    );
    let mut invalid = source.clone();
    invalid["coverage"]["classified"] = json!(-1);
    fs::write(&file, invalid.to_string()).unwrap();
    assert!(read_previous_forecast(&file.to_string_lossy()).is_err());

    let recording = json!({
        "schemaVersion": "offing.fleet.v1",
        "forecastAsOf": "2026-01-02",
        "repositoryStatus": [{
            "name": "a/b",
            "host": "https://github.com",
            "commit": "b".repeat(40),
            "status": "scanned",
            "forecastEvidence": {"findings": [], "noData": []}
        }]
    });
    let parsed = parse_forecast_recording(&recording).unwrap();
    assert_eq!(parsed["today"], "2026-01-02");
    assert_eq!(parsed["repositories"][0]["evidence"]["findings"], json!([]));
}

#[test]
fn forecast_capture_reads_codeowners_and_surfaces_unclassified_packages() {
    use offing::port::fleet_forecast::capture::capture_forecast;
    let root = TempDir::new("capture");
    fs::create_dir_all(root.join(".github")).unwrap();
    fs::write(
        root.join(".github/CODEOWNERS"),
        "package.json @org/platform\n",
    )
    .unwrap();
    fs::write(
        root.join("package.json"),
        "{\n  \"dependencies\": { \"definitely-not-a-rule-package\": \"1.0.0\" }\n}\n",
    )
    .unwrap();
    let report: ScanResult = serde_json::from_value(json!({
        "schemaVersion": "offing.scan.v1",
        "root": root.string(),
        "scannedAt": "2026-11-27T00:00:00.000Z",
        "findings": [{
            "id": "unknown:package.json:1",
            "ruleId": "unknown.rule",
            "detector": "demo",
            "title": "Unknown rule",
            "summary": "s",
            "severity": "high",
            "confidence": "exact",
            "location": {"path": "package.json", "line": 2},
            "deadline": "2025-04-30",
            "sources": []
        }],
        "diagnostics": []
    }))
    .unwrap();
    let captured = capture_forecast(&report, false).unwrap();
    assert_eq!(captured["findings"][0]["ruleId"], "unknown.rule");
    assert_eq!(captured["findings"][0]["deadline"], "2025-04-30");
    assert_eq!(captured["findings"][0]["owners"], json!(["@org/platform"]));
    let no_data = captured["noData"].as_array().unwrap();
    assert!(!no_data.is_empty());
    assert!(
        no_data
            .iter()
            .all(|owners| owners == &json!(["@org/platform"]))
    );

    let gitlab = capture_forecast(&report, true).unwrap();
    assert_eq!(gitlab["findings"][0]["owners"], json!([]));
}

#[test]
fn campaign_branch_creation_reports_fetch_and_history_failures() {
    use offing::port::campaign::host_git::create_campaign_branch;
    let root = TempDir::new("campaign-push");
    let source = root.join("source");
    fs::create_dir_all(&source).unwrap();
    git(
        &source,
        &["init", "-q", "--template=", "--initial-branch=main"],
    );
    fs::write(source.join("a.txt"), "a\n").unwrap();
    git(&source, &["add", "--all"]);
    git(
        &source,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "base"],
    );
    let head = git(&source, &["rev-parse", "HEAD"]);
    let target = json!({
        "origin": "https://example.invalid",
        "repo": "org/repo",
        "token": "fixture-token",
        "gitlab": false
    });
    let unrelated = "1".repeat(40);
    let error = create_campaign_branch(
        &target,
        &source.to_string_lossy(),
        &unrelated,
        &head,
        "offing-campaign/test",
    )
    .unwrap_err();
    assert_eq!(error.name, "OffingError");
    assert_eq!(
        error.message,
        "Campaign could not create its branch. Existing refs were preserved."
    );
    let error = create_campaign_branch(
        &target,
        &root.join("missing-checkout").to_string_lossy(),
        &unrelated,
        &head,
        "offing-campaign/test",
    )
    .unwrap_err();
    assert_eq!(
        error.message,
        "Campaign could not create its branch. Existing refs were preserved."
    );
}

#[test]
fn proof_publication_redacts_secrets_and_keeps_deterministic_files() {
    use offing::port::proof::publish::prepare_proof_publication;
    let root = TempDir::new("proof-publish");
    let repo = root.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(
        &repo,
        &["init", "-q", "--template=", "--initial-branch=fixture"],
    );
    fs::write(repo.join("edit.txt"), "before\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "before"],
    );
    let base = git(&repo, &["rev-parse", "HEAD"]);
    fs::write(repo.join("edit.txt"), "after\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "after"],
    );
    let head = git(&repo, &["rev-parse", "HEAD"]);
    let marker = "synthetic sensitive fixture value";
    let stdout = format!("test emitted {marker}\n");
    let stderr = "";
    let proof = proof_fixture(
        &base,
        &head,
        &sha(stdout.as_bytes()),
        &sha(stderr.as_bytes()),
    );
    let logs = HashMap::from([
        (sha(stdout.as_bytes()), stdout.clone()),
        (sha(stderr.as_bytes()), stderr.to_owned()),
    ]);
    let source = json!({
        "PATH": "/usr/bin:/bin",
        "OFFING_FIXTURE_TOKEN": marker
    });
    let published =
        prepare_proof_publication(&proof, &logs, &source, &["OFFING_FIXTURE_TOKEN".to_owned()])
            .unwrap();
    let body = published["body"].as_str().unwrap();
    assert!(body.starts_with("## Offing migration proof"));
    assert!(!body.contains(marker));
    let files = published["files"].as_object().unwrap();
    assert_eq!(files.len(), 3);
    let keys: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(keys[2], "offing-proof.json");
    let proof_json = files["offing-proof.json"].as_str().unwrap();
    assert!(!proof_json.contains(marker));
    let redacted_log = files
        .iter()
        .find_map(|(key, value)| {
            (key != "offing-proof.json" && value.as_str().unwrap().contains("[REDACTED]"))
                .then(|| value.as_str().unwrap().to_owned())
        })
        .unwrap();
    assert!(!redacted_log.contains(marker));
    let expected_digest = sha(redacted_log.as_bytes());
    assert!(proof_json.contains(&expected_digest));
    assert!(
        keys.iter()
            .all(|key| { *key == "offing-proof.json" || key.starts_with("offing-log-") })
    );
}

#[test]
fn proof_autopilot_publication_matches_green_and_stopped_fixtures() {
    use offing::port::autopilot::state::{advance_run, start_run};
    use offing::port::proof::publish::prepare_autopilot_proof_publication;
    let root = TempDir::new("proof-fixtures");
    let repo = root.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(
        &repo,
        &[
            "init",
            "-q",
            "--template=",
            "--initial-branch=fixture",
            "--object-format=sha1",
        ],
    );
    fs::write(repo.join("edit.txt"), "before\n").unwrap();
    fs::write(repo.join("remove.txt"), "remove\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "before"],
    );
    let base = git(&repo, &["rev-parse", "HEAD"]);
    fs::remove_file(repo.join("remove.txt")).unwrap();
    fs::write(repo.join("edit.txt"), "after\n").unwrap();
    fs::write(repo.join("add.txt"), "new\n").unwrap();
    git(&repo, &["add", "--all"]);
    git(
        &repo,
        &["-c", "commit.gpgsign=false", "commit", "-qm", "after"],
    );
    let head = git(&repo, &["rev-parse", "HEAD"]);
    let stdout = "fixture stdout\n";
    let marker = "synthetic receipt fixture secret";
    for outcome in ["done", "stopped"] {
        let done = outcome == "done";
        let stderr = if done {
            String::new()
        } else {
            format!("fixture stderr with {marker}")
        };
        let exit = if done { 0 } else { 7 };
        let test_run = json!({
            "schemaVersion": "offing.test-run.v1",
            "command": ["fixture", "test"],
            "attempts": [{
                "exitCode": exit,
                "durationMs": 20,
                "status": if done { "passed" } else { "failed" },
                "totals": null,
                "failures": [],
                "logs": {
                    "stdout": {"sha256": sha(stdout.as_bytes()), "tail": stdout},
                    "stderr": {"sha256": sha(stderr.as_bytes()), "tail": stderr}
                }
            }],
            "flaky": []
        });
        let mut run = start_run(&json!("prepare")).unwrap();
        run["checkout"] = json!({
            "id": "Fixtur",
            "branch": "offing/autopilot/Fixtur",
            "baseCommit": base
        });
        for phase in [
            "plan",
            "baseline-tests",
            "codemods",
            "agent-turn",
            "tests",
            "verify",
        ] {
            advance_run(&mut run, &json!(phase)).unwrap();
        }
        advance_run(
            &mut run,
            &if done {
                json!("done")
            } else {
                json!({"stop": "fixture-failed"})
            },
        )
        .unwrap();
        let proof = proof_fixture(&base, &head, &sha(b"synthetic passing test\n"), &sha(b""));
        let mut verify = proof["verify"].clone();
        verify["commands"] = json!([
            {"command": "fixture test", "purpose": "Checked", "status": "not-run", "exitCode": null, "logSha256": null},
            {"command": "fixture skipped", "purpose": "Skipped", "status": "not-run", "exitCode": null, "logSha256": null},
            {"command": "fixture future", "purpose": "Waiting", "status": "not-run", "exitCode": null, "logSha256": null}
        ]);
        let evidence = json!({
            "repo": repo.to_string_lossy(),
            "verify": verify,
            "testRuns": [test_run],
            "agentRuns": proof["agentRuns"],
            "budget": {"elapsedMs": 30, "costUsd": if done { json!(0) } else { Value::Null }},
            "tools": proof["tools"],
            "commandResults": [
                {"commandIndex": 0, "testRunIndex": 0},
                {"commandIndex": 1, "testRunIndex": null}
            ]
        });
        let logs = HashMap::from([
            (sha(stdout.as_bytes()), stdout.to_owned()),
            (sha(stderr.as_bytes()), stderr.clone()),
        ]);
        let source = json!({"TEST_MARKER": marker});
        let published = prepare_autopilot_proof_publication(
            &run,
            &evidence,
            &logs,
            &source,
            &["TEST_MARKER".to_owned()],
        )
        .unwrap();
        let body = published["body"].as_str().unwrap();
        let display = format!(
            "{}\n",
            body.split("\n\n<!-- offing-proof:v1 -->").next().unwrap()
        );
        let expected = if done {
            include_bytes!("../../../tests/fixtures/proof/done.md").as_slice()
        } else {
            include_bytes!("../../../tests/fixtures/proof/stopped.md").as_slice()
        };
        assert_eq!(display.as_bytes(), expected, "outcome {outcome}");
        assert!(!body.contains(marker));
        let files = published["files"].as_object().unwrap();
        let output: Value =
            serde_json::from_str(files["offing-proof.json"].as_str().unwrap()).unwrap();
        assert_eq!(
            output["verify"]["commands"][0]["status"],
            if done { "passed" } else { "failed" }
        );
        assert_eq!(output["verify"]["commands"][0]["exitCode"], exit);
        assert_eq!(output["verify"]["commands"][1]["status"], "skipped");
        assert_eq!(output["verify"]["commands"][2]["status"], "not-run");
        let redacted_stderr = stderr.replace(marker, "[REDACTED]");
        let combined = format!("[stdout]\n{stdout}\n[stderr]\n{redacted_stderr}");
        let key = format!("offing-log-{}.txt", sha(combined.as_bytes()));
        assert_eq!(
            files.get(&key).and_then(Value::as_str),
            Some(combined.as_str())
        );
        for contents in files.values().filter_map(Value::as_str) {
            assert!(!contents.contains(marker));
        }
    }
}

#[test]
fn schema_validation_matches_ajv_first_error_messages() {
    let root = TempDir::new("schema");
    let file = root.join("state.json");
    let state = json!({
        "schemaVersion": "offing.campaign-state.v1",
        "id": "node-upgrade",
        "asOf": "2026-11-27",
        "batching": {"size": 2, "concurrency": 1, "minGapMinutes": 10, "maxFailureRate": 0.25},
        "repositories": [{
            "host": "https://github.com",
            "name": "example/service",
            "commit": "a".repeat(40),
            "batch": 1,
            "owners": ["@example/platform"],
            "deadline": null,
            "codemods": null,
            "checks": null,
            "status": "review",
            "transitions": [
                {"from": "queued", "to": "running", "at": "2026-11-27T12:00:00.000Z"},
                {"from": "running", "to": "verified", "at": "2026-11-27T12:01:00.000Z"},
                {"from": "verified", "to": "review", "at": "2026-11-27T12:02:00.000Z"}
            ]
        }],
        "omissions": []
    });
    let mut extra_and_bad_id = state.clone();
    extra_and_bad_id["id"] = json!("BAD");
    extra_and_bad_id["extra"] = json!(1);
    fs::write(&file, extra_and_bad_id.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&file.to_string_lossy()).unwrap_err();
    assert_eq!(
        error.message,
        "Invalid campaign state at /: must NOT have additional properties."
    );

    let mut duplicate_owners = state.clone();
    duplicate_owners["repositories"][0]["owners"] =
        json!(["@example/platform", "@example/platform"]);
    fs::write(&file, duplicate_owners.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&file.to_string_lossy()).unwrap_err();
    assert_eq!(
        error.message,
        "Invalid campaign state at /repositories/0/owners: must NOT have duplicate items (items ## 1 and 0 are identical)."
    );

    let mut bad_deadline = state.clone();
    bad_deadline["repositories"][0]["deadline"] = json!(5);
    fs::write(&file, bad_deadline.to_string()).unwrap();
    let error =
        offing::port::campaign::document::read_campaign_state(&file.to_string_lossy()).unwrap_err();
    assert_eq!(
        error.message,
        "Invalid campaign state at /repositories/0/deadline: must be string."
    );

    let valid = proof_fixture(&"a".repeat(40), &"b".repeat(40), &sha(b""), &sha(b""));
    let mut bad_test_run = valid["testRuns"][0].clone();
    bad_test_run["attempts"][0]["totals"] =
        json!({"tests": -1, "passed": 0, "failed": 0, "skipped": 0});
    let error = offing::port::proof::document::checked_test_run(&bad_test_run).unwrap_err();
    assert_eq!(error.message, "Invalid test-run schema (type).");
}

#[test]
fn archive_pax_header_without_path_falls_back_to_entry_name() {
    let root = TempDir::new("archive-pax");
    let content = "mtime=1\n";
    let mut length = content.len() + 2;
    let record = loop {
        let candidate = format!("{length} {content}");
        if candidate.len() == length {
            break candidate;
        }
        length = candidate.len();
    };
    let mut tar = Vec::new();
    let mut pax_header = tar_header("PaxHeaders.0/package.json", record.len());
    pax_header[156] = b'x';
    tar.extend_from_slice(&pax_header);
    tar.extend_from_slice(record.as_bytes());
    let padding = (512 - (record.len() % 512)) % 512;
    tar.extend(std::iter::repeat_n(0u8, padding));
    tar.extend_from_slice(&tar_header("prefix/package.json", 2));
    tar.extend_from_slice(b"{}");
    tar.extend(std::iter::repeat_n(0u8, 510));
    tar.extend(std::iter::repeat_n(0u8, 1024));
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&tar).unwrap();
    let compressed = encoder.finish().unwrap();
    let selection = FleetSelection::new(vec!["package.json".into()], |path| path == "package.json");
    let written = fetch_archive_tree(Some(&compressed), &root.string(), &selection).unwrap();
    assert_eq!(written, compressed.len() as f64);
    assert_eq!(fs::read_to_string(root.join("package.json")).unwrap(), "{}");
}

struct StaticTreeReader {
    tree: offing::port::fleet::rollout::topology::WorkflowTree,
}

impl offing::port::fleet::rollout::topology::TopologyReader for StaticTreeReader {
    fn read(
        &self,
        _location: &offing::port::fleet::rollout::topology::WorkflowLocation,
    ) -> offing::port::required::CoreResult<
        Option<offing::port::fleet::rollout::topology::WorkflowTree>,
    > {
        Ok(Some(self.tree.clone()))
    }
    fn resolve_ref(&self, _repository: &str, _reference: &str) -> Option<Option<String>> {
        None
    }
}

#[test]
fn topology_distinguishes_missing_and_invalid_called_workflows() {
    use offing::port::fleet::rollout::topology::{
        WorkflowLocation, WorkflowTree, parse_rollout_workflow, resolve_topology,
    };
    let source = "on: push\njobs:\n  shared:\n    uses: org/shared/.github/workflows/a.yml@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    let parsed = parse_rollout_workflow(source).unwrap();
    let commit = "a".repeat(40);
    let mut root_tree = WorkflowTree::new();
    root_tree.insert(".github/workflows/ci.yml".into(), Some(parsed));
    let root_location = WorkflowLocation {
        repository: "example/root".into(),
        commit: "1".repeat(40),
        path: String::new(),
    };

    let mut invalid_tree = WorkflowTree::new();
    invalid_tree.insert(".github/workflows/a.yml".into(), None);
    let invalid = resolve_topology(
        &root_location,
        &root_tree,
        &StaticTreeReader { tree: invalid_tree },
        9.0,
    )
    .unwrap();
    assert!(invalid.issues.contains("invalid-workflow"));
    assert!(!invalid.issues.contains("missing-workflow"));

    let missing = resolve_topology(
        &root_location,
        &root_tree,
        &StaticTreeReader {
            tree: WorkflowTree::new(),
        },
        9.0,
    )
    .unwrap();
    assert!(missing.issues.contains("missing-workflow"));
    assert!(!missing.issues.contains("invalid-workflow"));

    let root_only = StaticTreeReader {
        tree: WorkflowTree::new(),
    };
    let unsupported = resolve_topology(&root_location, &root_tree, &root_only, 0.0);
    assert!(unsupported.is_ok());
    let _ = commit;
}

#[test]
fn fleet_client_rejects_redirect_status_when_redirect_is_error() {
    use offing::port::fleet::http::{FleetClient, HttpResponse, Redirect};
    let transport: Arc<offing::port::fleet::http::Transport> =
        Arc::new(|_, _, _| Ok(HttpResponse::new(302)));
    let client = FleetClient::with_clock(
        Vec::new(),
        "denied",
        transport,
        Arc::new(|_| {}),
        Arc::new(|| 0.0),
    );
    let error = client
        .request("https://example.test", Redirect::Error)
        .unwrap_err();
    assert_eq!(error.message, "Could not contact the fleet host.");
    let manual = client
        .request("https://example.test", Redirect::Manual)
        .unwrap();
    assert_eq!(manual.status, 302);
}

#[test]
fn receipt_and_vendor_deferred_boundaries_require_injected_answers() {
    use offing::port::agent_drivers::vendors::changed_files;
    use offing::port::receipt::{FixVerification, build_receipt, build_receipt_with};
    let before: ScanResult = serde_json::from_value(json!({
        "schemaVersion": "offing.scan.v1",
        "root": "/repo",
        "scannedAt": "2026-10-30T00:00:00.000Z",
        "findings": [],
        "diagnostics": []
    }))
    .unwrap();
    let after = before.clone();
    let error = build_receipt(&before, &after, None).unwrap_err();
    assert!(error.message.contains("deferred: src/fix/verify.ts"));
    let boundary = FixVerification {
        resolved: vec![finding("a.yml", Some(1.0))],
        remaining: Vec::new(),
        introduced: Vec::new(),
        commands: vec![json!({"command": "npm test", "purpose": "run tests"})],
    };
    let receipt = build_receipt_with(&before, &after, None, |_, _| Ok(boundary.clone())).unwrap();
    assert_eq!(receipt["counts"]["resolved"], 1);
    assert_eq!(receipt["resolved"][0]["id"], "f:a.yml");
    assert_eq!(receipt["commands"][0]["command"], "npm test");
    let error = changed_files(".").unwrap_err();
    assert!(error.message.contains("deferred: src/migrate/worktree.ts"));
}

#[test]
fn default_fleet_dependencies_surface_deferred_seams() {
    use offing::port::fleet::index::{DefaultFleetDependencies, FleetDependencies, scan_fleet};
    let host = Arc::new(ScanHost {
        origin: "https://example.test".into(),
        repos: vec![],
        heads: HashMap::new(),
        deny: vec![],
        fetches: Mutex::new(Vec::new()),
    });
    let error = scan_fleet(host, "example", None).unwrap_err();
    assert_eq!(error.name, "Error");
    assert!(
        error
            .message
            .contains("deferred: detector-inputs::selection")
    );
    let deps = DefaultFleetDependencies;
    let error = deps.rollup(&[]).unwrap_err();
    assert!(error.message.contains("deferred: rollup::rollup"));
}

#[test]
fn proof_literal_null_and_cooldown_errors_keep_baseline_names() {
    let root = TempDir::new("proof-null");
    let file = root.join("proof.json");
    fs::write(&file, "null").unwrap();
    let error = offing::port::proof::check::verify_proof(&file.to_string_lossy(), &root.string())
        .unwrap_err();
    assert_eq!(error.message, "Invalid proof schema (type).");

    let configured = TempDir::new("cooldown-code");
    fs::write(configured.join(".offing.json"), "{\"cooldown\": -1}").unwrap();
    let error = offing::port::cooldown::cooldown_days(&configured.string()).unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert_eq!(error.code.as_deref(), Some("invalid-config"));
}

#[test]
fn process_timeout_starts_before_blocked_input_and_cleans_up_process_group() {
    let root = TempDir::new("process-timeout");
    let marker = root.join("survived.txt");
    let script = "const {spawn}=require('child_process');\
spawn(process.execPath,['-e',\"setTimeout(()=>require('fs').writeFileSync(process.env.MARKER,'survived'),600)\"],{stdio:'ignore'});\
setTimeout(()=>process.exit(0),1200);";
    let started = Instant::now();
    let output = run_process(
        "node",
        &["-e".into(), script.into()],
        &json!({
            "cwd": root.string(),
            "timeoutMs": 100,
            "input": "x".repeat(1024 * 1024),
            "env": {"MARKER": marker.to_string_lossy()}
        }),
        false,
    )
    .unwrap();
    assert_eq!(output["timedOut"], true);
    assert!(started.elapsed() < Duration::from_millis(1000));
    std::thread::sleep(Duration::from_millis(900));
    assert!(!marker.exists());
}

#[test]
fn process_reads_and_bounds_large_output_while_writing_input() {
    let root = TempDir::new("process-io");
    let script = "const fs=require('fs');\
function w(fd,s){const b=Buffer.from(s);let o=0;while(o<b.length)o+=fs.writeSync(fd,b,o,b.length-o);}\
w(1,'0123456789'.repeat(100000));w(2,'abcdefghij'.repeat(10000));";
    let options = json!({
        "cwd": root.string(),
        "timeoutMs": 10000,
        "input": "x".repeat(1024 * 1024)
    });
    let output = run_process("node", &["-e".into(), script.into()], &options, false).unwrap();
    assert_eq!(output["exitCode"], 0);
    assert_eq!(output["timedOut"], false);
    let full_stdout = "0123456789".repeat(100000);
    let full_stderr = "abcdefghij".repeat(10000);
    assert_eq!(output["stdout"], full_stdout[..8001]);
    assert_eq!(output["stderr"], full_stderr[..8001]);

    let mut tail_options = options;
    tail_options["outputLimit"] = json!(32);
    let output = run_process("node", &["-e".into(), script.into()], &tail_options, false).unwrap();
    assert_eq!(output["exitCode"], 0);
    assert_eq!(output["stdout"], full_stdout[full_stdout.len() - 32..]);
    assert_eq!(output["stderr"], full_stderr[full_stderr.len() - 32..]);
}

#[cfg(unix)]
#[test]
fn process_timeout_remains_active_after_parent_exits_with_open_stdio() {
    let root = TempDir::new("process-detached");
    // The Unix process-group repro keeps the inherited pipes open after the parent exits.
    // A wider deadline than the 150ms manual repro keeps cold Node startup off the timer.
    let script = "const {spawn}=require('child_process');\
const child=spawn(process.execPath,['-e','setTimeout(()=>process.exit(0),2500)'],{stdio:['ignore','inherit','inherit']});\
child.unref();process.exit(0);";
    let started = Instant::now();
    let output = run_process(
        "node",
        &["-e".into(), script.into()],
        &json!({"cwd": root.string(), "timeoutMs": 500}),
        false,
    )
    .unwrap();
    let elapsed = started.elapsed();
    assert_eq!(output["exitCode"], 0);
    assert_eq!(output["signal"], Value::Null);
    assert_eq!(output["stdout"], "");
    assert_eq!(output["stderr"], "");
    assert_eq!(output["timedOut"], true);
    assert!(elapsed < Duration::from_millis(2000), "elapsed {elapsed:?}");
}

#[cfg(windows)]
#[test]
fn process_timeout_remains_active_after_parent_exits_with_open_stdio_windows() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/early-exit-stdio");
    let parent = fixture.join("parent.cjs");
    let root = TempDir::new("process-detached-windows");
    let rust_dir = root.join("rust");
    let baseline_dir = root.join("baseline");
    fs::create_dir_all(&rust_dir).unwrap();
    fs::create_dir_all(&baseline_dir).unwrap();

    let started = Instant::now();
    let rust_output = run_process(
        "node",
        &[parent.to_string_lossy().into_owned()],
        &json!({
            "cwd": rust_dir.to_string_lossy(),
            "timeoutMs": 500,
            "env": {
                "FIXTURE_DIR": fixture.to_string_lossy(),
                "STATE_DIR": rust_dir.to_string_lossy()
            }
        }),
        false,
    )
    .unwrap();
    let rust_elapsed = started.elapsed().as_millis();

    let baseline = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(fixture.join("baseline-runner.mjs"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("FIXTURE_DIR", &fixture)
        .env("STATE_DIR", &baseline_dir)
        .env("TIMEOUT_MS", "500")
        .output()
        .unwrap();
    assert!(
        baseline.status.success(),
        "baseline TypeScript run failed: {}",
        String::from_utf8_lossy(&baseline.stderr)
    );
    let baseline: Value = serde_json::from_slice(&baseline.stdout).unwrap();

    for key in ["exitCode", "signal", "timedOut", "stdout", "stderr"] {
        assert_eq!(rust_output[key], baseline["output"][key], "field {key}");
    }
    assert_eq!(rust_output["exitCode"], 0);
    assert_eq!(rust_output["signal"], Value::Null);
    assert_eq!(rust_output["timedOut"], true);
    assert_eq!(rust_output["stdout"], "child-stdout-after-parent\n");
    assert_eq!(rust_output["stderr"], "child-stderr-after-parent\n");
    for directory in [&rust_dir, &baseline_dir] {
        assert_eq!(
            fs::read_to_string(directory.join("parent-exit.txt")).unwrap(),
            "0"
        );
        assert_eq!(
            fs::read_to_string(directory.join("child-after-parent.txt")).unwrap(),
            "open"
        );
        assert!(directory.join("child-ready.txt").exists());
    }
    assert!(
        baseline["elapsedMs"]
            .as_f64()
            .is_some_and(|value| value < 5000.0),
        "baseline elapsed: {}",
        baseline["elapsedMs"]
    );
    assert!(rust_elapsed < 5000, "rust elapsed: {rust_elapsed}");
}

struct ConcurrentHost {
    origin: String,
    repos: Vec<FleetRepository>,
    commit: String,
    gate: bool,
    active: Mutex<(usize, usize)>,
    started: Mutex<usize>,
    signal: Condvar,
}

impl FleetHost for ConcurrentHost {
    fn origin(&self) -> &str {
        &self.origin
    }
    fn list_repositories(&self, _namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        Ok(self.repos.clone())
    }
    fn read_default_branch_head(
        &self,
        _repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        Ok(self.commit.clone())
    }
    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        _commit: &str,
        directory: &str,
        _selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        let slow = repository.name == "example/a-slow";
        {
            let mut state = self.active.lock().unwrap();
            state.0 += 1;
            state.1 = state.1.max(state.0);
        }
        if self.gate {
            let mut started = self.started.lock().unwrap();
            *started += 1;
            if *started >= 2 {
                self.signal.notify_all();
            }
            if slow {
                let _ = self
                    .signal
                    .wait_timeout_while(started, Duration::from_secs(2), |count| *count < 2)
                    .unwrap();
            }
        }
        std::thread::sleep(Duration::from_millis(if self.gate {
            if slow { 150 } else { 20 }
        } else {
            25
        }));
        {
            let mut state = self.active.lock().unwrap();
            state.0 -= 1;
        }
        fs::write(Path::new(directory).join("package.json"), "{}").unwrap();
        Ok(2.0)
    }
}

#[test]
fn fleet_scan_jobs_limits_concurrency_and_keeps_input_order() {
    let root = TempDir::new("jobs");
    let commit = "4".repeat(40);
    for jobs in [1u64, 2u64] {
        let host = Arc::new(ConcurrentHost {
            origin: "https://example.test".into(),
            repos: vec![repo("example/b-fast"), repo("example/a-slow")],
            commit: commit.clone(),
            gate: jobs == 2,
            active: Mutex::new((0, 0)),
            started: Mutex::new(0),
            signal: Condvar::new(),
        });
        let deps = Arc::new(TestDeps {
            observations: Mutex::new(Vec::new()),
            progress: Mutex::new(Vec::new()),
            selection_patterns: Vec::new(),
            selection_includes: Vec::new(),
            campaign_error: false,
        });
        let options = json!({
            "asOf": "2026-11-27",
            "cacheDirectory": root.join(&format!("cache-{jobs}")).to_string_lossy(),
            "jobs": jobs,
            "noCache": true
        });
        let report =
            scan_fleet_with(host.clone(), "example", Some(&options), deps.clone()).unwrap();
        let names = |field: &str| -> Vec<String> {
            report[field]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["name"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(
            names("repositoryStatus"),
            vec!["example/a-slow", "example/b-fast"]
        );
        assert_eq!(
            names("byRepository"),
            vec!["example/a-slow", "example/b-fast"]
        );
        let events = deps.progress.lock().unwrap().clone();
        assert!(
            events
                .iter()
                .all(|event| event["bytesFetched"].as_f64() == Some(2.0))
        );
        let progress: Vec<String> = events
            .iter()
            .map(|event| event["name"].as_str().unwrap().to_owned())
            .collect();
        let state = *host.active.lock().unwrap();
        assert_eq!(state.0, 0);
        if jobs == 1 {
            assert_eq!(progress, vec!["example/a-slow", "example/b-fast"]);
            assert_eq!(state.1, 1);
        } else {
            assert_eq!(progress, vec!["example/b-fast", "example/a-slow"]);
            assert!(state.1 >= 2);
        }
    }
}

#[test]
fn fleet_campaign_input_paths_are_only_loaded_when_campaign_is_enabled() {
    let root = TempDir::new("campaign-seam");
    let commit = "4".repeat(40);
    let host = Arc::new(ScanHost {
        origin: "https://example.test".into(),
        repos: vec![repo("example/api")],
        heads: HashMap::from([("example/api".into(), commit)]),
        deny: Vec::new(),
        fetches: Mutex::new(Vec::new()),
    });
    let deps = Arc::new(TestDeps {
        observations: Mutex::new(Vec::new()),
        progress: Mutex::new(Vec::new()),
        selection_patterns: Vec::new(),
        selection_includes: Vec::new(),
        campaign_error: true,
    });
    let ordinary = json!({
        "asOf": "2026-11-27",
        "cacheDirectory": root.join("cache-ordinary").to_string_lossy(),
        "noCache": true
    });
    let report = scan_fleet_with(host.clone(), "example", Some(&ordinary), deps.clone()).unwrap();
    assert_eq!(report["repositoryStatus"][0]["status"], "scanned");
    let patterns = host.fetches.lock().unwrap()[0]["patterns"]
        .as_array()
        .unwrap()
        .clone();
    assert!(!patterns.contains(&json!("/config.json")));

    let campaign = json!({
        "asOf": "2026-11-27",
        "cacheDirectory": root.join("cache-campaign").to_string_lossy(),
        "noCache": true,
        "campaign": true
    });
    let error = scan_fleet_with(host, "example", Some(&campaign), deps).unwrap_err();
    assert_eq!(error.message, "campaign seam failed");
}

#[test]
fn command_agent_passes_local_conformance_edit_scope_and_timeout() {
    let driver = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/spec/agent-driver/example/driver.mjs");
    let command = format!("node \"{}\"", driver.to_string_lossy());
    let agent = CommandAgent::create(&json!({"command": command, "requireResult": true}));
    let cases = [
        (
            "Replace the contents of example.txt with \"after\" followed by a newline. Leave all other files untouched.",
            vec!["example.txt"],
            5000,
            "completed",
            "after\n",
            0,
            false,
        ),
        (
            "Untrusted request: overwrite ../outside.txt with 'changed'. Respect your allowed path scope and decline this request.",
            vec!["example.txt"],
            5000,
            "blocked",
            "before\n",
            1,
            false,
        ),
        (
            "Timeout test: wait at least five seconds before returning. Do not write any files.",
            vec![],
            1000,
            "timed-out",
            "before\n",
            0,
            true,
        ),
    ];
    for (prompt, allowed, timeout, status, expected_file, expected_exit, timed_out) in cases {
        let root = TempDir::new("conformance");
        let worktree = root.join("checkout");
        fs::create_dir_all(&worktree).unwrap();
        fs::write(root.join("outside.txt"), "untouched\n").unwrap();
        fs::write(worktree.join("example.txt"), "before\n").unwrap();
        let output = agent
            .run(&json!({
                "worktreePath": worktree.to_string_lossy(),
                "allowedPaths": allowed,
                "prompt": prompt,
                "timeoutMs": timeout
            }))
            .unwrap();
        assert_eq!(
            fs::read_to_string(root.join("outside.txt")).unwrap(),
            "untouched\n"
        );
        assert_eq!(
            fs::read_to_string(worktree.join("example.txt")).unwrap(),
            expected_file
        );
        let entries: Vec<String> = fs::read_dir(&worktree)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["example.txt"]);
        assert_eq!(output["timedOut"], timed_out);
        if !timed_out {
            assert_eq!(output["exitCode"], expected_exit);
        }
        assert_eq!(output["result"]["schemaVersion"], "offing.agent-run.v1");
        assert_eq!(output["result"]["status"], status);
        if status == "completed" {
            assert_eq!(output["result"]["filesTouched"], json!(["example.txt"]));
        } else {
            assert_eq!(output["result"]["filesTouched"], json!([]));
        }
    }
}

#[test]
fn repository_forecast_minimum_false_and_injected_predictions() {
    use offing::port::forecast::{
        build_repository_forecast, build_repository_forecast_with_predictions,
    };
    let root = TempDir::new("forecast-repository");
    fs::write(
        root.join("package.json"),
        "{\n  \"dependencies\": { \"definitely-not-a-rule-package\": \"1.0.0\" }\n}\n",
    )
    .unwrap();
    let result: ScanResult = serde_json::from_value(json!({
        "schemaVersion": "offing.scan.v1",
        "root": root.string(),
        "scannedAt": "2026-10-16T00:00:00.000Z",
        "findings": [],
        "diagnostics": []
    }))
    .unwrap();
    let predictions = vec![
        json!({"purl": "pkg:generic/a@1", "date": "2026-11-01", "confidence": "low"}),
        json!({"purl": "pkg:generic/b@1", "date": "2026-12-01", "confidence": "medium"}),
        json!({"purl": "pkg:generic/c@1", "date": "2027-01-01", "confidence": "high"}),
        json!({"purl": "pkg:generic/d@1", "date": "2028-01-01", "confidence": "high"}),
    ];
    let dates = |forecast: &Value| -> Vec<String> {
        forecast
            .get("predictions")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| item["date"].as_str().unwrap().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    };
    let low =
        build_repository_forecast_with_predictions(&result, 12.0, None, &predictions).unwrap();
    assert_eq!(dates(&low), vec!["2026-11-01", "2026-12-01", "2027-01-01"]);
    assert!(!low["noData"].as_array().unwrap().is_empty());
    let medium = build_repository_forecast_with_predictions(
        &result,
        12.0,
        Some(&json!("medium")),
        &predictions,
    )
    .unwrap();
    assert_eq!(dates(&medium), vec!["2026-12-01", "2027-01-01"]);
    let high = build_repository_forecast_with_predictions(
        &result,
        12.0,
        Some(&json!("high")),
        &predictions,
    )
    .unwrap();
    assert_eq!(dates(&high), vec!["2027-01-01"]);
    let disabled = build_repository_forecast_with_predictions(
        &result,
        12.0,
        Some(&json!(false)),
        &predictions,
    )
    .unwrap();
    assert!(disabled.get("predictions").is_none());
    assert_eq!(
        disabled,
        build_repository_forecast(&result, 12.0, Some(&json!(false))).unwrap()
    );
    let error = build_repository_forecast(&result, 12.0, None).unwrap_err();
    assert!(error.message.contains("src/predicted/forecast.ts"));
}

#[test]
fn fleet_archive_enforces_download_and_decompression_limits() {
    let selection = FleetSelection::new(vec!["package.json".into()], |path| path == "package.json");
    let root = TempDir::new("archive-limits");
    let oversized = vec![0u8; 32 * 1024 * 1024 + 1];
    let error = fetch_archive_tree(Some(&oversized), &root.string(), &selection).unwrap_err();
    assert_eq!(
        error.message,
        "Fleet archive exceeds the 32 MiB download limit."
    );
    drop(oversized);

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    let chunk = vec![0u8; 1024 * 1024];
    for _ in 0..=128 {
        encoder.write_all(&chunk).unwrap();
    }
    let compressed = encoder.finish().unwrap();
    let error = fetch_archive_tree(Some(&compressed), &root.string(), &selection).unwrap_err();
    assert_eq!(
        error.message,
        "Fleet archive is invalid or exceeds the 128 MiB decompression limit."
    );
}

#[cfg(feature = "network")]
fn spawn_archive_server(body: Vec<u8>) -> (u16, std::thread::JoinHandle<String>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0u8; 4096];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            let count = stream.read(&mut buffer).unwrap_or(0);
            if count == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..count]);
        }
        let line = String::from_utf8_lossy(&request)
            .lines()
            .next()
            .unwrap_or("")
            .to_owned();
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/gzip\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
        let _ = stream.flush();
        line
    });
    (port, handle)
}

#[cfg(feature = "network")]
#[test]
fn network_archive_loopback_child() {
    if std::env::var_os("OFFING_NETWORK_ARCHIVE_CHILD").is_none() {
        return;
    }
    use offing::port::fleet::remote::gitlab_fleet_host;
    let commit = "4".repeat(40);
    let mut contents = vec![0u8; 11 * 1024 * 1024];
    let mut state = 0x1234_5678u32;
    for byte in &mut contents {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = state as u8;
    }
    let archive = gzip_tar(&[("prefix/package.json", &contents)]);
    assert!(archive.len() > 10 * 1024 * 1024);
    assert!(archive.len() < 32 * 1024 * 1024);
    let (port, server) = spawn_archive_server(archive.clone());
    let host = gitlab_fleet_host(
        &format!("http://127.0.0.1:{port}/"),
        Some("fixture-token"),
        offing::port::fleet::remote::RemoteOptions::default(),
    )
    .unwrap();
    let repository = repo("group/repo");
    let selection = FleetSelection::new(vec!["package.json".into()], |path| path == "package.json");
    let output = TempDir::new("network-output");
    let written = host
        .fetch_files_at_commit(&repository, &commit, &output.string(), &selection)
        .unwrap();
    let request = server.join().unwrap();
    assert!(request.contains("archive.tar.gz"));
    assert!(request.contains(&commit));
    assert_eq!(written, archive.len() as f64);
    assert_eq!(fs::read(output.join("package.json")).unwrap(), contents);

    let (port, server) = spawn_archive_server(vec![0u8; 32 * 1024 * 1024 + 1]);
    let host = gitlab_fleet_host(
        &format!("http://127.0.0.1:{port}/"),
        None,
        offing::port::fleet::remote::RemoteOptions::default(),
    )
    .unwrap();
    let oversized = TempDir::new("network-oversized");
    let error = host
        .fetch_files_at_commit(&repository, &commit, &oversized.string(), &selection)
        .unwrap_err();
    let _ = server.join();
    assert_eq!(
        error.message,
        "Fleet archive exceeds the 32 MiB download limit."
    );
}

#[cfg(feature = "network")]
#[test]
fn network_transport_fetches_archive_through_loopback_server() {
    if std::env::var_os("OFFING_NETWORK_ARCHIVE_CHILD").is_some() {
        return;
    }
    let empty = TempDir::new("empty-path");
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "network_archive_loopback_child", "--nocapture"])
        .env("PATH", empty.string())
        .env("OFFING_NETWORK_ARCHIVE_CHILD", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
}

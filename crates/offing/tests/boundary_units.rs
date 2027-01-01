use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::cle_ingest::{CLE_FILE_NAME, CleIngestOptions, ingest_cle, path_to_file_url};
use offing::port::conformance::checks::bounds;
use offing::port::conformance::index::{
    ConformanceCheck, ConformanceDetector, ConformanceFixture, run_detector_conformance,
};
use offing::port::diff::{compare_findings, diff_refs, parse_range, render_diff_text};
use offing::port::engine::detect::EngineDetector;
use offing::port::kube_target::apply_kube_target;
use offing::port::required::CoreResult;
use offing::types::{DetectorContext, DetectorFinding, Finding, Severity, SourceLocation};
use serde_json::json;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Tree {
    root: PathBuf,
}

impl Tree {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "offing-boundary-{name}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let tree = Self { root };
        for (path, contents) in files {
            tree.write(path, contents);
        }
        tree
    }

    fn write(&self, path: &str, contents: &str) {
        let target = self.root.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(target, contents).unwrap();
    }

    fn path(&self) -> &str {
        self.root.to_str().unwrap()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn git(cwd: &str, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(cwd)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn ingests_installed_package_cle_documents_with_provenance() {
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/cle-ingest/packages");
    let repo = Tree::new("cle-fixture", &[]);
    for name in ["legacy-widget", "current-widget"] {
        let target = repo.root.join("node_modules").join(name);
        copy_dir(&fixtures.join(name), &target);
        let stored = target.join("package.json.fixture");
        if stored.exists() {
            std::fs::rename(stored, target.join("package.json")).unwrap();
        }
    }
    let scanned_at = "2025-06-15T12:00:00.000Z";
    let findings = ingest_cle(
        repo.path(),
        &CleIngestOptions {
            scanned_at: scanned_at.to_owned(),
        },
    )
    .unwrap();
    assert_eq!(findings.len(), 1);
    let finding = &findings[0];
    assert_eq!(finding.rule_id, "cle.endOfLife.npm-legacy-widget.2");
    assert_eq!(finding.severity, Severity::High);
    assert_eq!(finding.deadline.as_deref(), Some("2024-01-01"));
    assert_eq!(finding.location.path, "node_modules/legacy-widget/cle.json");
    assert_eq!(finding.location.line, Some(1.0));
    assert!(finding.summary.contains("1.x line is end of life"));
    assert_eq!(finding.sources[0].title, "Maintainer CLE declaration");
    let cle_path = repo
        .root
        .join("node_modules/legacy-widget/cle.json")
        .to_string_lossy()
        .into_owned();
    assert_eq!(finding.sources[0].url, path_to_file_url(&cle_path));
    assert_eq!(
        finding.sources[1].url,
        "https://example.com/legacy-widget/eol"
    );
    assert_eq!(
        ingest_cle(
            repo.path(),
            &CleIngestOptions {
                scanned_at: scanned_at.to_owned()
            }
        )
        .unwrap(),
        findings
    );
}

fn package_with_cle(effective: &str) -> Tree {
    let repo = Tree::new("cle-dated", &[]);
    let package = repo.root.join("node_modules/dated-widget");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("package.json"),
        json!({"name": "dated-widget", "version": "1.0.0"}).to_string(),
    )
    .unwrap();
    let document = json!({
        "$schema": "https://tc54.org/schemas/cle/cle-1.0.0.schema.json",
        "identifier": "pkg:npm/dated-widget",
        "updatedAt": "2024-01-01T00:00:00Z",
        "events": [{
            "id": 1,
            "type": "endOfLife",
            "effective": effective,
            "published": "2024-01-01T00:00:00Z",
            "versions": [{"range": "vers:npm/*"}],
            "description": "Dated CLE event for scheduled-vs-reached tests."
        }]
    });
    std::fs::write(package.join(CLE_FILE_NAME), document.to_string()).unwrap();
    repo
}

#[cfg(unix)]
#[test]
fn cle_scheduled_uses_time_of_day_when_scan_timestamp_has_no_seconds() {
    const CHILD: &str = "OFFING_CLE_UTC_DETAILS_CHILD";
    if std::env::var(CHILD).as_deref() != Ok("1") {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "cle_scheduled_uses_time_of_day_when_scan_timestamp_has_no_seconds",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("TZ", "UTC")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "TZ=UTC: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cle-ingest/dated-scheduled");
    let repo = Tree::new("cle-dated-scheduled", &[]);
    copy_dir(
        &fixture,
        &repo.root.join("node_modules").join("dated-widget"),
    );
    // TZ=UTC oracle comparisons for the same fixture and effective 2027-01-01T10:00:00Z:
    // 09:30 -> scheduled/low, 10:00 -> reached/high, 10:30 -> reached/high.
    let cases = [
        (
            "2027-01-01T09:30",
            Severity::Low,
            true,
            "End of life scheduled (maintainer CLE)",
            "Time-of-day CLE event. Scheduled for 2027-01-01.",
        ),
        (
            "2027-01-01T10:00",
            Severity::High,
            false,
            "End of life (maintainer CLE)",
            "Time-of-day CLE event. Effective 2027-01-01.",
        ),
        (
            "2027-01-01T10:30",
            Severity::High,
            false,
            "End of life (maintainer CLE)",
            "Time-of-day CLE event. Effective 2027-01-01.",
        ),
    ];
    for (scan_at, severity, scheduled, title, summary) in cases {
        let findings = ingest_cle(
            repo.path(),
            &CleIngestOptions {
                scanned_at: scan_at.to_owned(),
            },
        )
        .unwrap();
        assert_eq!(findings.len(), 1, "{scan_at}");
        let finding = &findings[0];
        assert_eq!(
            finding.id, "cle.endOfLife.npm-dated-widget.1:node_modules/dated-widget/cle.json:1",
            "{scan_at}"
        );
        assert_eq!(
            finding.rule_id, "cle.endOfLife.npm-dated-widget.1",
            "{scan_at}"
        );
        assert_eq!(
            finding.location.path, "node_modules/dated-widget/cle.json",
            "{scan_at}"
        );
        assert_eq!(finding.deadline.as_deref(), Some("2027-01-01"), "{scan_at}");
        assert_eq!(finding.severity, severity, "{scan_at}");
        assert_eq!(finding.title, title, "{scan_at}");
        assert_eq!(finding.summary, summary, "{scan_at}");
        assert_eq!(scheduled, title.contains("scheduled"), "{scan_at}");
    }
}

#[test]
fn cle_scan_timestamp_without_offset_uses_the_local_timezone() {
    const CHILD: &str = "OFFING_CLE_TIMEZONE_CHILD";
    const EXPECTED: &str = "OFFING_CLE_TIMEZONE_EXPECTED";
    if std::env::var(CHILD).as_deref() == Ok("1") {
        let expected = match std::env::var(EXPECTED).as_deref() {
            Ok("low") => Severity::Low,
            Ok("high") => Severity::High,
            other => panic!("invalid expected severity: {other:?}"),
        };
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cle-ingest/dated-scheduled");
        let repo = Tree::new("cle-timezone-child", &[]);
        copy_dir(
            &fixture,
            &repo.root.join("node_modules").join("dated-widget"),
        );
        let findings = ingest_cle(
            repo.path(),
            &CleIngestOptions {
                scanned_at: "2027-01-01T09:30".to_owned(),
            },
        )
        .unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, expected);
        assert_eq!(
            findings[0].title.contains("scheduled"),
            expected == Severity::Low
        );
        return;
    }
    #[cfg(unix)]
    let cases = [("UTC", "low"), ("America/New_York", "high")];
    #[cfg(not(unix))]
    let cases: [(&str, &str); 0] = [];
    for (timezone, expected) in cases {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "cle_scan_timestamp_without_offset_uses_the_local_timezone",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("TZ", timezone)
            .env(EXPECTED, expected)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{timezone}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[cfg(unix)]
#[test]
fn cle_dst_gap_and_seconds_less_utc_timestamp_match_oracle() {
    const CHILD: &str = "OFFING_CLE_DST_CHILD";
    if std::env::var(CHILD).as_deref() == Ok("1") {
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cle-ingest/dated-dst");
        let repo = Tree::new("cle-dst-child", &[]);
        copy_dir(&fixture, &repo.root.join("node_modules").join("dst-widget"));
        for scanned_at in ["2027-03-14T02:30", "2027-03-14T07:30Z"] {
            let findings = ingest_cle(
                repo.path(),
                &CleIngestOptions {
                    scanned_at: scanned_at.to_owned(),
                },
            )
            .unwrap();
            assert_eq!(findings.len(), 1, "{scanned_at}");
            let finding = &findings[0];
            assert_eq!(
                finding.id, "cle.endOfLife.npm-dst-widget.1:node_modules/dst-widget/cle.json:1",
                "{scanned_at}"
            );
            assert_eq!(finding.severity, Severity::Low, "{scanned_at}");
            assert_eq!(
                finding.title, "End of life scheduled (maintainer CLE)",
                "{scanned_at}"
            );
            assert_eq!(
                finding.summary, "DST CLE event. Scheduled for 2027-03-14.",
                "{scanned_at}"
            );
        }
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "cle_dst_gap_and_seconds_less_utc_timestamp_match_oracle",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env("TZ", "America/New_York")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "TZ=America/New_York: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn cle_scheduled_reached_and_equal_effective_dates_follow_decision_0010() {
    let scan_at = "2025-06-15T12:00:00.000Z";
    let options = CleIngestOptions {
        scanned_at: scan_at.to_owned(),
    };
    let past = package_with_cle("2024-01-01T00:00:00Z");
    let past_findings = ingest_cle(past.path(), &options).unwrap();
    assert_eq!(past_findings[0].severity, Severity::High);
    assert_eq!(past_findings[0].deadline.as_deref(), Some("2024-01-01"));
    assert!(past_findings[0].summary.contains("Effective 2024-01-01"));
    assert!(
        past_findings[0]
            .title
            .starts_with("End of life (maintainer CLE)")
    );

    let future = package_with_cle("2026-01-01T00:00:00Z");
    let future_findings = ingest_cle(future.path(), &options).unwrap();
    assert_eq!(future_findings[0].severity, Severity::Low);
    assert_eq!(future_findings[0].deadline.as_deref(), Some("2026-01-01"));
    assert_eq!(future_findings[0].id, past_findings[0].id);
    assert!(
        future_findings[0]
            .summary
            .contains("Scheduled for 2026-01-01")
    );
    assert!(future_findings[0].title.contains("scheduled"));

    let equal = package_with_cle(scan_at);
    let equal_findings = ingest_cle(equal.path(), &options).unwrap();
    assert_eq!(equal_findings[0].severity, Severity::High);
    assert_eq!(equal_findings[0].deadline.as_deref(), Some("2025-06-15"));
    assert!(equal_findings[0].summary.contains("Effective 2025-06-15"));
}

fn kube_finding(id: &str, path: &str, removed: &str) -> Finding {
    serde_json::from_value(json!({
        "id": id,
        "ruleId": id,
        "detector": "kubernetes",
        "title": "Removed API",
        "summary": format!("API no longer served as of v{removed}"),
        "severity": "high",
        "confidence": "exact",
        "location": { "path": path },
        "sources": []
    }))
    .unwrap()
}

#[test]
fn kube_target_filters_removed_apis_by_settings_and_nearest_chart() {
    let repo = Tree::new(
        "kube",
        &[(
            "chart/Chart.yaml",
            "apiVersion: v2\nname: c\nkubeVersion: \"<1.25.0-0\"\n",
        )],
    );
    let findings = vec![
        kube_finding("a", "ingress.yaml", "1.22"),
        kube_finding("b", "chart/templates/cronjob.yaml", "1.25"),
        kube_finding("c", "chart/templates/ingress.yaml", "1.22"),
    ];
    let kept = |settings: Option<serde_json::Value>| -> Vec<String> {
        apply_kube_target(repo.path(), &findings, settings.as_ref())
            .unwrap()
            .into_iter()
            .map(|finding| finding.location.path)
            .collect()
    };
    assert_eq!(
        kept(None),
        vec!["ingress.yaml", "chart/templates/ingress.yaml"]
    );
    assert_eq!(
        kept(Some(json!({"kubeVersion": "1.21"}))),
        Vec::<String>::new()
    );
    assert_eq!(
        kept(Some(json!({"kubeVersion": "1.22"}))),
        vec!["ingress.yaml", "chart/templates/ingress.yaml"]
    );
    assert_eq!(
        kept(Some(json!({"kubeVersion": "v1.25.3"}))),
        vec![
            "ingress.yaml",
            "chart/templates/cronjob.yaml",
            "chart/templates/ingress.yaml"
        ]
    );
    let error = apply_kube_target(
        repo.path(),
        &findings,
        Some(&json!({"kubeVersion": "newest"})),
    )
    .unwrap_err();
    assert!(error.message.contains("must look like 1.29"));
}

struct FileDetector;

impl EngineDetector for FileDetector {
    fn id(&self) -> &str {
        "fixture"
    }
    fn inputs(&self) -> Option<&offing::types::DetectorInputs> {
        static INPUTS: std::sync::OnceLock<offing::types::DetectorInputs> =
            std::sync::OnceLock::new();
        Some(INPUTS.get_or_init(|| offing::types::DetectorInputs {
            file_names: Some(vec!["package.json".into()]),
            extensions: None,
            directories: None,
            source_extensions: None,
        }))
    }
    fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        let contents = std::fs::read_to_string(Path::new(&context.root).join("package.json"))
            .unwrap_or_default();
        if !contents.contains("\"node\":\"18\"") {
            return Ok(Vec::new());
        }
        Ok(vec![
            serde_json::from_value(json!({
                "id": "npm.node.eol:package.json:1",
                "ruleId": "npm.node.eol",
                "title": "Node 18",
                "summary": "Node 18 is end of life.",
                "severity": "high",
                "location": { "path": "package.json", "line": 1 },
                "sources": [{ "title": "Source", "url": "https://example.com" }]
            }))
            .unwrap(),
        ])
    }
}

#[test]
fn kube_target_keeps_removed_apis_per_zero_and_open_minor_bounds() {
    let repo = Tree::new(
        "kube-bound",
        &[(
            "chart/Chart.yaml",
            "apiVersion: v2\nname: c\nkubeVersion: \"<1.0\"\n",
        )],
    );
    let findings = vec![
        kube_finding("v1", "chart/templates/a.yaml", "1.0"),
        kube_finding("v2", "plain.yaml", "1.0"),
    ];
    let kept = apply_kube_target(repo.path(), &findings, None).unwrap();
    assert_eq!(
        kept.iter()
            .map(|finding| finding.id.as_str())
            .collect::<Vec<_>>(),
        vec!["v2"]
    );
    let repo = Tree::new(
        "kube-wildcard",
        &[(
            "chart/Chart.yaml",
            "apiVersion: v2\nname: c\nkubeVersion: \"1.x\"\n",
        )],
    );
    let findings = vec![kube_finding("v1", "chart/templates/a.yaml", "1.99")];
    assert_eq!(
        apply_kube_target(repo.path(), &findings, None)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn diff_refs_scans_git_objects_without_touching_the_working_tree() {
    let repo = Tree::new("diff", &[]);
    git(repo.path(), &["init", "-q", "-b", "main"]);
    repo.write(
        "package.json",
        "{\"name\":\"x\",\"engines\":{\"node\":\"24\"}}",
    );
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "-q", "-m", "good"]);
    git(repo.path(), &["tag", "good"]);
    repo.write(
        "package.json",
        "{\"name\":\"x\",\"engines\":{\"node\":\"18\"}}",
    );
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "-q", "-m", "bad"]);
    git(repo.path(), &["tag", "bad"]);
    repo.write(
        "package.json",
        "{\"name\":\"x\",\"engines\":{\"node\":\"16\"}}",
    );

    let result = diff_refs(repo.path(), "good..bad", &[&FileDetector]).unwrap();
    assert_eq!(result.base, "good");
    assert_eq!(result.head, "bad");
    assert_eq!(result.introduced.len(), 1);
    assert_eq!(result.fixed.len(), 0);
    assert_eq!(result.unchanged, 0);
    assert_eq!(result.introduced[0].id, "npm.node.eol:package.json:1");
    assert!(render_diff_text(&result).contains("Introduced: 1  Fixed: 0  Unchanged: 0"));
    assert_eq!(
        Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(repo.path())
            .output()
            .unwrap()
            .stdout,
        b" M package.json\n"
    );

    let reversed = diff_refs(repo.path(), "bad..good", &[&FileDetector]).unwrap();
    assert_eq!(reversed.introduced.len(), 0);
    assert_eq!(reversed.fixed.len(), 1);
    assert_eq!(parse_range("main...HEAD").unwrap_err().name, "DiffError");
    let _ = compare_findings(&[], &[]).unwrap();
}

struct EmptyDetector;

impl ConformanceDetector for EmptyDetector {
    fn id(&self) -> &str {
        "empty"
    }
    fn scan(&self, _root: &str) -> CoreResult<Vec<DetectorFinding>> {
        Ok(Vec::new())
    }
}

#[test]
fn conformance_runs_bounds_and_wraps_errors_with_guarantee_names() {
    let repo = Tree::new("conformance", &[("present.txt", "x\n")]);
    let fixture = ConformanceFixture {
        name: "clean".into(),
        root: repo.path().into(),
        expected_findings: Vec::new(),
    };
    run_detector_conformance(
        &EmptyDetector,
        std::slice::from_ref(&fixture),
        &[bounds::bounds_check()],
    )
    .unwrap();

    let bad = DetectorFinding {
        id: "bad".into(),
        rule_id: "bad".into(),
        title: "Bad".into(),
        summary: "Bad".into(),
        severity: Severity::Low,
        confidence: None,
        location: SourceLocation {
            path: "node_modules/pkg/index.js".into(),
            line: Some(1.0),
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
    };
    let failure = bounds::run(&[bad], repo.path()).unwrap_err();
    assert_eq!(
        failure.message,
        "finding \"bad\" came from vendored directory \"node_modules\""
    );
    let extra = ConformanceCheck::new("extra", |_, _| {
        Err(offing::port::required::JsError::error("boom"))
    });
    let error = run_detector_conformance(&EmptyDetector, &[fixture], &[extra]).unwrap_err();
    assert_eq!(error.name, "ConformanceError");
    assert_eq!(
        error.message,
        "Detector \"empty\" violated the \"extra\" guarantee for fixture \"clean\": boom"
    );
}

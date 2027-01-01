use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::engine::detect::{
    EngineDetector, build_repo_file_index, content_hashes_equal, default_confidence,
    fingerprints_equal, should_disable_cache_for_detector,
};
use offing::port::engine::discover::build_scan_coverage;
use offing::port::engine::index::{
    ScanOptions, apply_repository_settings, cached_repository_findings, scan_projects,
    scan_repository, scan_repository_findings,
};
use offing::port::engine::report::render_multi_scan_text;
use offing::port::node_file_system::NodeFileSystem;
use offing::port::paid_support::with_paid_support;
use offing::port::required::CoreResult;
use offing::port::scan_cache::ScanCache;
use offing::types::{
    Confidence, DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs, Finding,
    MigrationImpactLevel, ScanFileSystem, Severity,
};
use serde_json::json;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "offing-engine-rust-{name}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (path, contents) in files {
            let target = root.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(target, contents).unwrap();
        }
        Self { root }
    }

    fn path(&self) -> &str {
        self.root.to_str().unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

type ScanFn = Box<dyn Fn(&DetectorContext) -> CoreResult<Vec<DetectorFinding>>>;
type AnalyzeFn = Box<dyn Fn(&DetectorContext) -> CoreResult<DetectorAnalysis>>;

struct StubDetector {
    api_version: String,
    id: String,
    version: Option<String>,
    code: String,
    inputs: Option<DetectorInputs>,
    scan: ScanFn,
    analyze: Option<AnalyzeFn>,
}

impl StubDetector {
    fn new(
        id: &str,
        scan: impl Fn(&DetectorContext) -> CoreResult<Vec<DetectorFinding>> + 'static,
    ) -> Self {
        Self {
            api_version: "offing.detector.v1".into(),
            id: id.into(),
            version: None,
            code: "function scan() {}".into(),
            inputs: None,
            scan: Box::new(scan),
            analyze: None,
        }
    }

    fn with_inputs(mut self, inputs: DetectorInputs) -> Self {
        self.inputs = Some(inputs);
        self
    }

    fn with_version(mut self, version: &str) -> Self {
        self.version = Some(version.into());
        self
    }

    fn with_analyze(
        mut self,
        analyze: impl Fn(&DetectorContext) -> CoreResult<DetectorAnalysis> + 'static,
    ) -> Self {
        self.analyze = Some(Box::new(analyze));
        self
    }
}

impl EngineDetector for StubDetector {
    fn api_version(&self) -> &str {
        &self.api_version
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }
    fn code(&self) -> &str {
        &self.code
    }
    fn inputs(&self) -> Option<&DetectorInputs> {
        self.inputs.as_ref()
    }
    fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        (self.scan)(context)
    }
    fn analyze(&self, context: &DetectorContext) -> Option<CoreResult<DetectorAnalysis>> {
        self.analyze.as_ref().map(|analyze| analyze(context))
    }
}

fn inputs(file_names: &[&str]) -> DetectorInputs {
    DetectorInputs {
        file_names: Some(file_names.iter().map(|name| (*name).to_owned()).collect()),
        extensions: None,
        directories: None,
        source_extensions: None,
    }
}

fn detector_finding(path: &str) -> DetectorFinding {
    serde_json::from_value(json!({
        "id": format!("fixture:{path}"),
        "ruleId": "fixture.rule",
        "title": "Title",
        "summary": "Summary",
        "severity": "low",
        "location": { "path": path },
        "sources": [{ "title": "Source", "url": "https://example.com/source" }]
    }))
    .unwrap()
}

#[test]
fn builds_repo_file_index_for_basenames_and_extensions() {
    let index = build_repo_file_index(&[
        "src/App.TS".into(),
        "package.json".into(),
        "lib/util.js".into(),
        "Makefile".into(),
        ".env".into(),
        "a.b.c".into(),
        "packages\\api\\package.json".into(),
        "nested/util.js".into(),
    ]);
    assert_eq!(
        index.by_base_name.get("package.json").unwrap(),
        &vec![
            "package.json".to_owned(),
            "packages/api/package.json".to_owned()
        ]
    );
    assert_eq!(
        index.by_extension.get(".ts").unwrap(),
        &vec!["src/App.TS".to_owned()]
    );
    assert_eq!(
        index.by_extension.get(".js").unwrap(),
        &vec!["lib/util.js".to_owned(), "nested/util.js".to_owned()]
    );
    assert_eq!(
        index.by_extension.get(".c").unwrap(),
        &vec!["a.b.c".to_owned()]
    );
    assert!(!index.by_extension.contains_key(".env"));
    assert!(!index.by_extension.contains_key("makefile"));
    assert_eq!(index.by_base_name.get("app.ts").unwrap().len(), 1);
    assert_eq!(index.all.len(), 8);
}

#[test]
fn compares_fingerprints_and_hashes_exactly() {
    let live = vec![Some(json!({"path": "a.json", "size": 1, "mtimeMs": 10}))];
    assert!(fingerprints_equal(
        &[json!({"path": "a.json", "size": 1, "mtimeMs": 10})],
        &live
    ));
    assert!(!fingerprints_equal(&[], &live));
    assert!(!fingerprints_equal(
        &[json!({"path": "a.json", "size": 2, "mtimeMs": 10})],
        &live
    ));
    assert!(!fingerprints_equal(&[json!({"path": "a.json"})], &live));
    assert!(!fingerprints_equal(
        &[json!({"path": "a.json", "size": null, "mtimeMs": 10})],
        &live
    ));
    assert!(!fingerprints_equal(
        &[json!({"path": "a.json", "size": 1, "mtimeMs": 10})],
        &[None]
    ));

    let hashes = vec![json!({"path": "a.json", "hash": "abc"})];
    assert!(content_hashes_equal(
        &[json!({"path": "a.json", "hash": "abc"})],
        &hashes
    ));
    assert!(!content_hashes_equal(&[], &hashes));
    assert!(!content_hashes_equal(
        &[json!({"path": "a.json", "hash": "zzz"})],
        &hashes
    ));
}

#[test]
fn classifies_lockfile_and_explicit_confidence() {
    for path in [
        "package-lock.json",
        "npm-shrinkwrap.json",
        "go.sum",
        "pubspec.lock",
        "packages.lock.json",
        "gemfile.lock",
        "composer.lock",
        "cargo.lock",
        "poetry.lock",
        "uv.lock",
        "pipfile.lock",
        "yarn.lock",
        "Gemfile.Lock",
        "nested/dir/package-lock.json",
        "nested/go.sum/",
        "foo-lock.json",
        "foo.lock",
        "foo.lockfile",
        "foo.lock.js",
        "lock",
        "lock.json",
    ] {
        assert_eq!(
            default_confidence(&detector_finding(path)).unwrap(),
            Confidence::InferredFromLock,
            "{path}"
        );
    }
    for path in [
        "package.json",
        "requirements.txt",
        "block.json",
        "clock.json",
        "locket.json",
        "my_lock_file",
        "foo.lockb",
        "src/go.sum.bak",
        "mygo.sum",
        "dir\\go.sum",
        "dir\\npm-shrinkwrap.json",
        "README.md",
    ] {
        assert_eq!(
            default_confidence(&detector_finding(path)).unwrap(),
            Confidence::Exact,
            "{path}"
        );
    }
    let mut range = detector_finding("package-lock.json");
    range.confidence = Some(Confidence::Range);
    assert_eq!(default_confidence(&range).unwrap(), Confidence::Range);
}

#[test]
fn disables_cache_for_missing_or_skipped_inputs() {
    for directory in [
        ".git",
        ".hg",
        ".venv",
        "venv",
        "node_modules",
        "vendor",
        "dist",
        "build",
        "target",
        "coverage",
        ".mypy_cache",
        ".pytest_cache",
        ".ruff_cache",
        ".tox",
    ] {
        let with_slash =
            StubDetector::new("fixture", |_| Ok(Vec::new())).with_inputs(DetectorInputs {
                file_names: None,
                extensions: None,
                directories: Some(vec![format!("{directory}/")]),
                source_extensions: None,
            });
        let detector =
            StubDetector::new("fixture", |_| Ok(Vec::new())).with_inputs(DetectorInputs {
                file_names: None,
                extensions: None,
                directories: Some(vec![directory.into()]),
                source_extensions: None,
            });
        assert!(should_disable_cache_for_detector(&detector), "{directory}");
        assert!(
            should_disable_cache_for_detector(&with_slash),
            "{directory}/"
        );
    }
    let no_inputs = StubDetector::new("fixture", |_| Ok(Vec::new()));
    assert!(should_disable_cache_for_detector(&no_inputs));
    let empty = StubDetector::new("fixture", |_| Ok(Vec::new())).with_inputs(DetectorInputs {
        file_names: None,
        extensions: None,
        directories: Some(Vec::new()),
        source_extensions: None,
    });
    assert!(!should_disable_cache_for_detector(&empty));
}

#[test]
fn scan_without_detectors_reports_no_data_or_coverage() {
    let repo = Scratch::new("no-detectors", &[]);
    let result = scan_repository(repo.path(), &[], None).unwrap();
    assert!(result.findings.is_empty());
    assert_eq!(result.diagnostics, vec!["No detectors are enabled."]);
    assert!(result.data.is_none());
    assert!(result.coverage.is_none());
    assert!(result.selection.is_none());
    assert_eq!(result.unclassified.unwrap().count, 0.0);
}

#[test]
fn scan_attributes_confidences_sorts_findings_and_records_no_detector_cache_manifest() {
    let repo = Scratch::new("no-inputs", &[("package-lock.json", "{}\n")]);
    let detector = StubDetector::new("fixture", |_| {
        Ok(vec![
            detector_finding("scanned.txt"),
            detector_finding("package-lock.json"),
        ])
    })
    .with_version("2.0");
    let mut options = ScanOptions {
        scanned_at: Some("2026-01-02T03:04:05.000Z".into()),
        no_cache: Some(true),
        data_version: Some("test-data".into()),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(result.scanned_at, "2026-01-02T03:04:05.000Z");
    assert_eq!(
        result
            .findings
            .iter()
            .map(|finding| (
                finding.detector.as_str(),
                finding.location.path.as_str(),
                finding.confidence
            ))
            .collect::<Vec<_>>(),
        vec![
            ("fixture", "package-lock.json", Confidence::InferredFromLock),
            ("fixture", "scanned.txt", Confidence::Exact),
        ]
    );
    assert!(result.diagnostics.is_empty());
    let data = result.data.unwrap();
    assert_eq!(data.source, velella_ebb::types::domain::DataOrigin::Bundled);
}

#[test]
fn a_detector_with_inputs_matching_no_file_is_not_run() {
    let repo = Scratch::new("no-match", &[("README.md", "readme\n")]);
    let calls = Rc::new(RefCell::new(0usize));
    let calls_clone = Rc::clone(&calls);
    let cache = Scratch::new("no-match-cache", &[]);
    let detector = StubDetector::new("fixture", move |_| {
        *calls_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]));
    let mut options = ScanOptions {
        cache_directory: Some(cache.path().to_owned()),
        data_version: Some("test-data".into()),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(*calls.borrow(), 0);
    assert!(result.findings.is_empty());
}

#[test]
fn a_cached_manifest_reuses_findings_without_running_the_detector() {
    let repo = Scratch::new("manifest", &[("package.json", "{}\n")]);
    let cache_dir = Scratch::new("manifest-cache", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let calls = Rc::new(RefCell::new(0usize));
    let calls_clone = Rc::clone(&calls);
    let detector = StubDetector::new("fixture", move |_| {
        *calls_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let mut options = ScanOptions {
        data_version: Some("v1".into()),
        cache: Some(&mut cache),
        scanned_at: Some("2026-01-02T03:04:05.000Z".into()),
        ..Default::default()
    };
    let first = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(*calls.borrow(), 1);
    let second = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(second.findings, first.findings);
    let third = {
        let mut changed = ScanOptions {
            data_version: Some("v2".into()),
            cache: options.cache.take(),
            ..Default::default()
        };
        let result = scan_repository(repo.path(), &[&detector], Some(&mut changed)).unwrap();
        options.cache = changed.cache.take();
        result
    };
    assert_eq!(*calls.borrow(), 2);
    assert_eq!(third.findings.len(), 1);
}

#[test]
fn no_cache_skips_cache_writes_and_reports_unclassified_references() {
    let repo = Scratch::new("unclassified", &[("a.json", "{}\n")]);
    let detector = StubDetector::new("fixture", |_| Ok(Vec::new())).with_analyze(|_| {
        Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: vec![offing::types::DetectorUnclassifiedReference {
                component: "owner/action".into(),
                reference: "abc".into(),
                reason: "unknown-sha".into(),
                location: offing::types::SourceLocation {
                    path: ".github/workflows/ci.yml".into(),
                    line: Some(4.0),
                    column: None,
                    json_pointer: None,
                },
            }],
        })
    });
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    let unclassified = result.unclassified.unwrap();
    assert_eq!(unclassified.count, 1.0);
    assert_eq!(unclassified.references[0].detector, "fixture");
    assert_eq!(
        unclassified.references[0].location.path,
        ".github/workflows/ci.yml"
    );
}

fn no_cache_scenarios(env_no_cache: bool) {
    let repo = Scratch::new("tri-state-scan", &[("package.json", "{}\n")]);
    let calls = Rc::new(RefCell::new(0usize));
    let calls_clone = Rc::clone(&calls);
    let detector = StubDetector::new("fixture", move |_| {
        *calls_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");

    let explicit_cache = Scratch::new("tri-state-explicit-cache", &[]);
    let mut options = ScanOptions {
        no_cache: Some(false),
        cache_directory: Some(explicit_cache.path().to_owned()),
        data_version: Some("v1".into()),
        scanned_at: Some("2026-01-02T03:04:05.000Z".into()),
        ..Default::default()
    };
    scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(*calls.borrow(), 1);
    assert!(std::fs::read_dir(explicit_cache.path()).unwrap().count() > 0);
    scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(*calls.borrow(), 1, "explicit noCache=false reuses cache");

    let counted_cache = Scratch::new("tri-state-small-cache", &[]);
    let counted_calls = Rc::new(RefCell::new(0usize));
    let counted_clone = Rc::clone(&counted_calls);
    let counted = StubDetector::new("fixture", move |_| {
        *counted_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let mut true_options = ScanOptions {
        no_cache: Some(true),
        cache_directory: Some(counted_cache.path().to_owned()),
        data_version: Some("v1".into()),
        ..Default::default()
    };
    scan_repository(repo.path(), &[&counted], Some(&mut true_options)).unwrap();
    assert_eq!(*counted_calls.borrow(), 1);
    assert_eq!(std::fs::read_dir(counted_cache.path()).unwrap().count(), 0);

    let unset_cache = Scratch::new("tri-state-unset-cache", &[]);
    let unset_calls = Rc::new(RefCell::new(0usize));
    let unset_clone = Rc::clone(&unset_calls);
    let unset = StubDetector::new("fixture", move |_| {
        *unset_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let mut unset_options = ScanOptions {
        cache_directory: Some(unset_cache.path().to_owned()),
        data_version: Some("v1".into()),
        ..Default::default()
    };
    scan_repository(repo.path(), &[&unset], Some(&mut unset_options)).unwrap();
    scan_repository(repo.path(), &[&unset], Some(&mut unset_options)).unwrap();
    if env_no_cache {
        assert_eq!(
            *unset_calls.borrow(),
            2,
            "unset noCache follows OFFING_NO_CACHE=1"
        );
        assert_eq!(std::fs::read_dir(unset_cache.path()).unwrap().count(), 0);
    } else {
        assert_eq!(
            *unset_calls.borrow(),
            1,
            "unset noCache caches when env is off"
        );
        assert!(std::fs::read_dir(unset_cache.path()).unwrap().count() > 0);
    }

    let first = Scratch::new("tri-state-first", &[("package.json", "{}\n")]);
    let second = Scratch::new(
        "tri-state-second",
        &[("package.json", "{\"name\":\"second\"}\n")],
    );
    let project_cache = Scratch::new("tri-state-project-cache", &[]);
    let project_calls = Rc::new(RefCell::new(0usize));
    let project_clone = Rc::clone(&project_calls);
    let project_detector = StubDetector::new("fixture", move |_| {
        *project_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let paths = vec![first.path().to_owned(), second.path().to_owned()];
    let mut project_options = ScanOptions {
        no_cache: Some(false),
        cache_directory: Some(project_cache.path().to_owned()),
        data_version: Some("v1".into()),
        ..Default::default()
    };
    scan_projects(&paths, &[&project_detector], Some(&mut project_options)).unwrap();
    assert_eq!(*project_calls.borrow(), 2);
    scan_projects(&paths, &[&project_detector], Some(&mut project_options)).unwrap();
    assert_eq!(*project_calls.borrow(), 2, "projects reuse cache");
    assert!(std::fs::read_dir(project_cache.path()).unwrap().count() > 0);

    let unset_project_cache = Scratch::new("tri-state-project-unset-cache", &[]);
    let unset_project_calls = Rc::new(RefCell::new(0usize));
    let unset_project_clone = Rc::clone(&unset_project_calls);
    let unset_project_detector = StubDetector::new("fixture", move |_| {
        *unset_project_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let mut unset_project_options = ScanOptions {
        cache_directory: Some(unset_project_cache.path().to_owned()),
        data_version: Some("v1".into()),
        ..Default::default()
    };
    scan_projects(
        &paths,
        &[&unset_project_detector],
        Some(&mut unset_project_options),
    )
    .unwrap();
    scan_projects(
        &paths,
        &[&unset_project_detector],
        Some(&mut unset_project_options),
    )
    .unwrap();
    if env_no_cache {
        assert_eq!(*unset_project_calls.borrow(), 4);
        assert_eq!(
            std::fs::read_dir(unset_project_cache.path())
                .unwrap()
                .count(),
            0
        );
    } else {
        assert_eq!(*unset_project_calls.borrow(), 2);
        assert!(
            std::fs::read_dir(unset_project_cache.path())
                .unwrap()
                .count()
                > 0
        );
    }
}

#[test]
fn no_cache_options_follow_explicit_and_env_semantics() {
    if std::env::var("OFFING_USAGE_CACHE_CHILD").as_deref() == Ok("1") {
        let env_no_cache = std::env::var("OFFING_NO_CACHE").as_deref() == Ok("1");
        no_cache_scenarios(env_no_cache);
        return;
    }
    for (label, env_no_cache) in [("on", true), ("off", false)] {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "no_cache_options_follow_explicit_and_env_semantics",
                "--nocapture",
            ])
            .env("OFFING_USAGE_CACHE_CHILD", "1");
        if env_no_cache {
            command.env("OFFING_NO_CACHE", "1");
        } else {
            command.env_remove("OFFING_NO_CACHE");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{label}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn incompatible_detector_stops_before_scanning() {
    let repo = Scratch::new("incompatible", &[]);
    let mut detector = StubDetector::new("bad", |_| Ok(Vec::new()));
    detector.api_version = "0".into();
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let error = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap_err();
    assert!(error.message.contains("Unsupported detector API"));
}

#[test]
fn coverage_names_ecosystems_and_files_for_matching_inputs() {
    let repo = Scratch::new(
        "coverage",
        &[("package.json", "{}\n"), ("go.mod", "module example\n")],
    );
    let npm = StubDetector::new("npm", |_| Ok(Vec::new())).with_inputs(inputs(&["package.json"]));
    let go = StubDetector::new("go", |_| Ok(Vec::new())).with_inputs(inputs(&["go.mod"]));
    let detectors: Vec<&dyn EngineDetector> = vec![&npm, &go];
    let coverage = build_scan_coverage(
        repo.path(),
        &detectors,
        &["Cargo.toml".into()],
        None,
        None::<&dyn ScanFileSystem>,
    )
    .unwrap();
    assert_eq!(coverage.ecosystems, vec!["go", "npm"]);
    assert_eq!(coverage.files_read, vec!["go.mod", "package.json"]);
    assert_eq!(coverage.unsupported_files, vec!["Cargo.toml"]);
    assert!(coverage.truncated.is_none());
}

#[test]
fn coverage_walk_sets_truncated_at_its_limit_and_returns_full_coverage_without_one() {
    let repo = Scratch::new(
        "coverage-limit",
        &[
            ("package.json", "{}\n"),
            ("a/package.json", "{}\n"),
            ("b/package.json", "{}\n"),
            ("c/package.json", "{}\n"),
            ("d/package.json", "{}\n"),
            ("e/package.json", "{}\n"),
        ],
    );
    let npm = StubDetector::new("npm", |_| Ok(Vec::new())).with_inputs(inputs(&["package.json"]));
    let detectors: Vec<&dyn EngineDetector> = vec![&npm];
    let coverage = build_scan_coverage(repo.path(), &detectors, &[], Some(3.0), None).unwrap();
    assert_eq!(coverage.truncated, Some(true));
    let full = build_scan_coverage(repo.path(), &detectors, &[], None, None).unwrap();
    assert!(full.truncated.is_none());
    assert!(full.files_read.len() >= 6);
    assert!(full.files_read.len() > coverage.files_read.len());
}

#[test]
fn scan_with_findings_records_coverage_ecosystems_files_and_unsupported() {
    let repo = Scratch::new(
        "coverage-findings",
        &[
            ("package.json", "{}\n"),
            ("README.md", "readme\n"),
            ("b.json", "{}\n"),
            (".github/workflows/ci.yml", "name: ci\n"),
        ],
    );
    let zeta = StubDetector::new("zeta", |_| Ok(Vec::new()))
        .with_inputs(inputs(&["package.json"]))
        .with_analyze(|_| {
            let mut second = detector_finding("package.json");
            second.id = "zeta:two".into();
            second.rule_id = "zeta.other".into();
            Ok(DetectorAnalysis {
                findings: vec![detector_finding("package.json"), second],
                unclassified: vec![
                    offing::types::DetectorUnclassifiedReference {
                        component: "x".into(),
                        reference: "y".into(),
                        reason: "why".into(),
                        location: offing::types::SourceLocation {
                            path: "z.txt".into(),
                            line: None,
                            column: None,
                            json_pointer: None,
                        },
                    },
                    offing::types::DetectorUnclassifiedReference {
                        component: "x".into(),
                        reference: "y".into(),
                        reason: "why".into(),
                        location: offing::types::SourceLocation {
                            path: "weird.txt".into(),
                            line: None,
                            column: None,
                            json_pointer: None,
                        },
                    },
                    offing::types::DetectorUnclassifiedReference {
                        component: "x".into(),
                        reference: "y".into(),
                        reason: "why".into(),
                        location: offing::types::SourceLocation {
                            path: "a.txt".into(),
                            line: None,
                            column: None,
                            json_pointer: None,
                        },
                    },
                    offing::types::DetectorUnclassifiedReference {
                        component: "x".into(),
                        reference: "y".into(),
                        reason: "why".into(),
                        location: offing::types::SourceLocation {
                            path: "a.txt".into(),
                            line: None,
                            column: None,
                            json_pointer: None,
                        },
                    },
                ],
            })
        });
    let alpha = StubDetector::new("alpha", |_| Ok(vec![detector_finding("b.json")]))
        .with_inputs(inputs(&["b.json"]));
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&zeta, &alpha], Some(&mut options)).unwrap();
    let coverage = result.coverage.unwrap();
    assert_eq!(coverage.ecosystems, vec!["alpha", "zeta"]);
    assert_eq!(
        coverage.files_read,
        vec![
            ".github/workflows/ci.yml",
            "b.json",
            "package.json",
            "README.md"
        ]
    );
    assert_eq!(
        coverage.unsupported_files,
        vec!["a.txt", "weird.txt", "z.txt"]
    );
    assert_eq!(
        result
            .findings
            .iter()
            .map(|finding| finding.id.as_str())
            .collect::<Vec<_>>(),
        vec!["fixture:b.json", "fixture:package.json", "zeta:two"]
    );
}

#[test]
fn scan_without_detectors_does_not_write_scan_manifest() {
    let repo = Scratch::new("no-detector-cache", &[]);
    let cache_dir = Scratch::new("cache-no-detector", &[]);
    let mut options = ScanOptions {
        cache_directory: Some(cache_dir.path().to_owned()),
        ..Default::default()
    };
    scan_repository(repo.path(), &[], Some(&mut options)).unwrap();
    assert_eq!(std::fs::read_dir(cache_dir.path()).unwrap().count(), 0);
}

#[test]
fn scan_projects_scans_unique_paths_and_renders_counts() {
    let first = Scratch::new("multi-first", &[]);
    let second = Scratch::new("multi-second", &[]);
    let detector = StubDetector::new("fixture", |_| Ok(vec![detector_finding("file.txt")]));
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let result = scan_projects(
        &[
            second.path().to_owned(),
            first.path().to_owned(),
            second.path().to_owned(),
            first.path().to_owned(),
        ],
        &[&detector],
        Some(&mut options),
    )
    .unwrap();
    assert_eq!(result.projects.len(), 2);
    let mut paths: Vec<&str> = result.projects.iter().map(|p| p.path.as_str()).collect();
    paths.sort();
    assert_eq!(paths, {
        let mut expected = vec![first.path(), second.path()];
        expected.sort();
        expected
    });
    assert_eq!(result.total.projects, 2.0);
    assert_eq!(result.total.findings, 2.0);

    let empty = scan_projects(&[first.path().to_owned()], &[], Some(&mut options)).unwrap();
    assert_eq!(empty.total.projects, 1.0);
    assert_eq!(empty.total.findings, 0.0);
    assert_eq!(
        render_multi_scan_text(&empty),
        format!(
            "{}: 0 findings\n\nTotal: 0 findings across 1 project",
            first.path()
        )
    );
}

struct PassthroughFileSystem;

impl ScanFileSystem for PassthroughFileSystem {
    fn read_directory(&self, path: &str) -> std::io::Result<Vec<offing::types::DirectoryEntry>> {
        NodeFileSystem.read_directory(path)
    }
    fn read_bytes(&self, path: &str) -> std::io::Result<Vec<u8>> {
        NodeFileSystem.read_bytes(path)
    }
    fn read_text(&self, path: &str) -> std::io::Result<String> {
        NodeFileSystem.read_text(path)
    }
    fn size(&self, path: &str) -> std::io::Result<u64> {
        NodeFileSystem.size(path)
    }
    fn stat(&self, path: &str) -> std::io::Result<offing::types::FileStat> {
        NodeFileSystem.stat(path)
    }
    fn exists(&self, path: &str) -> std::io::Result<bool> {
        NodeFileSystem.exists(path)
    }
    fn real_path(&self, path: &str) -> std::io::Result<String> {
        NodeFileSystem.real_path(path)
    }
    fn write_text(&self, path: &str, content: &str) -> std::io::Result<()> {
        NodeFileSystem.write_text(path, content)
    }
    fn write_text_atomically(&self, path: &str, content: &str) -> std::io::Result<()> {
        NodeFileSystem.write_text_atomically(path, content)
    }
    fn copy(&self, from: &str, to: &str) -> std::io::Result<()> {
        NodeFileSystem.copy(from, to)
    }
    fn make_temporary_directory(&self, prefix: &str) -> std::io::Result<String> {
        NodeFileSystem.make_temporary_directory(prefix)
    }
    fn remove(&self, path: &str) -> std::io::Result<()> {
        NodeFileSystem.remove(path)
    }
}

#[test]
fn custom_filesystem_without_cache_does_not_touch_the_host_cache() {
    let repo = Scratch::new("custom-fs", &[("package.json", "{}\n")]);
    let cache_dir = Scratch::new("custom-fs-cache", &[]);
    let detector = StubDetector::new("fixture", |_| Ok(vec![detector_finding("package.json")]))
        .with_inputs(inputs(&["package.json"]));
    let file_system = PassthroughFileSystem;
    let mut options = ScanOptions {
        file_system: Some(&file_system),
        cache_directory: Some(cache_dir.path().to_owned()),
        data_version: Some("v1".into()),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(std::fs::read_dir(cache_dir.path()).unwrap().count(), 0);
}

#[test]
fn custom_filesystem_with_explicit_cache_enabled_still_avoids_the_host_cache() {
    let repo = Scratch::new("custom-fs-no-cache-repo", &[("package.json", "{}\n")]);
    let repo_cache = Scratch::new("custom-fs-no-cache-repo-cache", &[]);
    let first = Scratch::new(
        "custom-fs-no-cache-project-one",
        &[("package.json", "{\"name\":\"one\"}\n")],
    );
    let second = Scratch::new(
        "custom-fs-no-cache-project-two",
        &[("package.json", "{\"name\":\"two\"}\n")],
    );
    let project_cache = Scratch::new("custom-fs-no-cache-project-cache", &[]);
    let calls = Rc::new(RefCell::new(0usize));
    let calls_clone = Rc::clone(&calls);
    let detector = StubDetector::new("fixture", move |_| {
        *calls_clone.borrow_mut() += 1;
        Ok(vec![detector_finding("package.json")])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    let file_system = PassthroughFileSystem;
    let mut repository_options = ScanOptions {
        no_cache: Some(false),
        cache_directory: Some(repo_cache.path().to_owned()),
        data_version: Some("v1".into()),
        file_system: Some(&file_system),
        ..Default::default()
    };
    let result = scan_repository(repo.path(), &[&detector], Some(&mut repository_options)).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(std::fs::read_dir(repo_cache.path()).unwrap().count(), 0);
    scan_repository(repo.path(), &[&detector], Some(&mut repository_options)).unwrap();
    assert_eq!(*calls.borrow(), 2);
    assert_eq!(std::fs::read_dir(repo_cache.path()).unwrap().count(), 0);

    let paths = vec![first.path().to_owned(), second.path().to_owned()];
    let mut project_options = ScanOptions {
        no_cache: Some(false),
        cache_directory: Some(project_cache.path().to_owned()),
        data_version: Some("v1".into()),
        file_system: Some(&file_system),
        ..Default::default()
    };
    scan_projects(&paths, &[&detector], Some(&mut project_options)).unwrap();
    assert_eq!(std::fs::read_dir(project_cache.path()).unwrap().count(), 0);
    scan_projects(&paths, &[&detector], Some(&mut project_options)).unwrap();
    assert_eq!(*calls.borrow(), 6);
    assert_eq!(std::fs::read_dir(project_cache.path()).unwrap().count(), 0);
}

fn support_declaration() -> serde_json::Value {
    json!({
        "provider": "ubuntu-pro",
        "plan": "esm-apps",
        "distribution": "ubuntu",
        "release": "24.04",
        "entitlement": "active"
    })
}

fn support_evidence(until: &str) -> serde_json::Value {
    json!({
        "dated": true,
        "options": [{
            "provider": "ubuntu-pro",
            "plan": "esm-apps",
            "distribution": "ubuntu",
            "release": "24.04",
            "until": until
        }]
    })
}

#[test]
fn null_repository_settings_still_load_paid_support_from_config() {
    let repo = Scratch::new(
        "null-settings",
        &[(
            ".offing.json",
            &json!({ "support": [support_declaration()] }).to_string(),
        )],
    );
    let finding: Finding = serde_json::from_value(json!({
        "id": "fixture:a",
        "ruleId": "fixture.rule",
        "detector": "fixture",
        "title": "Title",
        "summary": "Summary",
        "severity": "low",
        "confidence": "exact",
        "location": { "path": "a" },
        "sources": []
    }))
    .unwrap();
    let detection = serde_json::to_value(&finding).unwrap();
    with_paid_support(&detection, &support_evidence("2024-06-01")).unwrap();
    let result = apply_repository_settings(
        repo.path(),
        &[finding],
        Some(&serde_json::Value::Null),
        Some("2024-01-01T00:00:00.000Z"),
    )
    .unwrap();
    assert_eq!(result[0].severity, Severity::Low);
    assert_eq!(result[0].deadline.as_deref(), Some("2024-06-01"));
    assert!(
        result[0]
            .summary
            .contains("relies on ubuntu-pro esm-apps support")
    );
}

#[test]
fn cached_findings_use_the_current_date_for_paid_support() {
    let repo = Scratch::new(
        "cached-support",
        &[
            ("package.json", "{}\n"),
            (
                ".offing.json",
                &json!({ "support": [support_declaration()] }).to_string(),
            ),
        ],
    );
    let cache_dir = Scratch::new("cached-support-cache", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let detector = StubDetector::new("fixture", |_| {
        let finding = detector_finding("package.json");
        let detection = serde_json::to_value(&finding).unwrap();
        with_paid_support(&detection, &support_evidence("2024-06-01")).unwrap();
        Ok(vec![finding])
    })
    .with_inputs(inputs(&["package.json"]))
    .with_version("1.0");
    {
        let mut options = ScanOptions {
            cache: Some(&mut cache),
            data_version: Some("v1".into()),
            ..Default::default()
        };
        scan_repository(repo.path(), &[&detector], Some(&mut options)).unwrap();
    }
    let cached = cached_repository_findings(
        repo.path(),
        &[&detector],
        &mut cache,
        "2024-01-01T00:00:00.000Z",
        "v1",
    )
    .unwrap()
    .unwrap();
    assert_eq!(cached[0].severity, Severity::High);
    assert_eq!(cached[0].deadline.as_deref(), Some("2024-06-01"));
}

#[test]
fn repository_findings_scanner_returns_sorted_findings() {
    let repo = Scratch::new("findings-only", &[("a.txt", "x\n")]);
    let detector = StubDetector::new("fixture", |_| {
        Ok(vec![
            serde_json::from_value(json!({
                "id": "fixture:two", "ruleId": "two", "title": "Second", "summary": "Second finding",
                "severity": "low", "location": { "path": "b.txt" },
                "sources": [{ "title": "Official source", "url": "https://example.com/two" }]
            })).unwrap(),
            serde_json::from_value(json!({
                "id": "fixture:one", "ruleId": "one", "title": "First", "summary": "First finding",
                "severity": "high", "location": { "path": "a.txt", "line": 4 },
                "sources": [{ "title": "Official source", "url": "https://example.com/one" }],
                "usages": [{
                    "kind": "call", "language": "typescript", "symbol": "example.run",
                    "location": { "path": "src/example.ts", "line": 3, "column": 1 },
                    "excerpt": "example.run();"
                }],
                "impact": { "usageCount": 1, "affectedFiles": 1, "level": "low" }
            })).unwrap(),
        ])
    });
    let findings = scan_repository_findings(repo.path(), &[&detector]).unwrap();
    assert_eq!(
        findings.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(),
        vec!["fixture:one", "fixture:two"]
    );
    assert_eq!(findings[0].severity, Severity::High);
    assert_eq!(
        findings[0].impact.as_ref().unwrap().level,
        MigrationImpactLevel::Low
    );
}

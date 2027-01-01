use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use offing::port::engine::detect::{
    CROSS_FILE_DETECTORS, DetectOptions, EngineDetector, FileHashReader, detector_version,
    read_current_detections, should_disable_cache_for_detector,
};
use offing::port::engine::index::{ScanOptions, cached_repository_findings, scan_repository};
use offing::port::node_file_system::NodeFileSystem;
use offing::port::required::CoreResult;
use offing::port::scan_cache::{ScanCache, compute_file_hash};
use offing::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs, DirectoryEntry, FileStat,
    ScanFileSystem,
};
use serde_json::{Value, json};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-detect-{name}-{}-{id}", std::process::id()));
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

type AnalyzeFn = Box<dyn Fn(&DetectorContext) -> CoreResult<DetectorAnalysis>>;

struct TestDetector {
    id: String,
    version: Option<String>,
    code: String,
    inputs: Option<DetectorInputs>,
    analyze: AnalyzeFn,
}

impl TestDetector {
    fn new(
        id: &str,
        inputs: Option<DetectorInputs>,
        analyze: impl Fn(&DetectorContext) -> CoreResult<DetectorAnalysis> + 'static,
    ) -> Self {
        Self {
            id: id.to_owned(),
            version: None,
            code: "fn analyze() {}".to_owned(),
            inputs,
            analyze: Box::new(analyze),
        }
    }

    fn with_version(mut self, version: &str) -> Self {
        self.version = Some(version.to_owned());
        self
    }
}

impl EngineDetector for TestDetector {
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
        Ok((self.analyze)(context)?.findings)
    }

    fn analyze(&self, context: &DetectorContext) -> Option<CoreResult<DetectorAnalysis>> {
        Some((self.analyze)(context))
    }
}

fn inputs(file_names: &[&str], directories: &[&str]) -> DetectorInputs {
    DetectorInputs {
        file_names: (!file_names.is_empty())
            .then(|| file_names.iter().map(|value| (*value).to_owned()).collect()),
        extensions: None,
        directories: (!directories.is_empty()).then(|| {
            directories
                .iter()
                .map(|value| (*value).to_owned())
                .collect()
        }),
        source_extensions: None,
    }
}

fn finding(id: &str, path: &str) -> DetectorFinding {
    serde_json::from_value(json!({
        "id": id,
        "ruleId": "fixture.rule",
        "title": "Title",
        "summary": "Summary",
        "severity": "low",
        "location": { "path": path },
        "sources": [{ "title": "Source", "url": "https://example.com/source" }]
    }))
    .unwrap()
}

fn finding_value(id: &str, detector: &str, path: &str) -> Value {
    json!({
        "id": id,
        "ruleId": "fixture.rule",
        "detector": detector,
        "title": "Title",
        "summary": "Summary",
        "severity": "low",
        "confidence": "exact",
        "location": { "path": path },
        "sources": [{ "title": "Source", "url": "https://example.com/source" }]
    })
}

fn analysis(findings: Vec<DetectorFinding>) -> DetectorAnalysis {
    DetectorAnalysis {
        findings,
        unclassified: Vec::new(),
    }
}

#[test]
fn current_detector_cache_reads_are_complete_read_only_and_keyed_to_content() {
    let root = Scratch::new("current-detections", &[("package.json", "{}")]);
    let cache_dir = Scratch::new("current-detections-cache", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let scanned_at = "2026-11-27T00:00:00.000Z";
    let data_version = "fixture";
    let observed = TestDetector::new("observed", Some(inputs(&["package.json"], &[])), |_| {
        panic!("reading cached evidence must not run a detector")
    });
    let empty = TestDetector::new("empty", Some(inputs(&["unused.json"], &[])), |_| {
        panic!("reading cached evidence must not run a detector")
    });
    let uncached = TestDetector::new("uncached", None, |_| {
        panic!("reading cached evidence must not run a detector")
    });
    let observed_version = detector_version(&observed).unwrap();
    let high = finding_value("error", "observed", "package.json");
    let low = finding_value("warn", "observed", "package.json");
    let manifest = json!({
        "detectorId": "observed",
        "detectorVersion": observed_version,
        "dataVersion": data_version,
        "files": [{ "path": "package.json", "hash": compute_file_hash(&Value::String("{}".into())).unwrap() }],
        "findings": [low, high],
        "unclassified": [{
            "detector": "observed",
            "component": "tool",
            "reference": "unknown",
            "reason": "missing rule",
            "location": { "path": "package.json" }
        }]
    });
    let detectors: Vec<&dyn EngineDetector> = vec![&empty, &observed, &uncached];
    let read = |cache: &mut ScanCache| {
        let mut reader = FileHashReader::new(root.path());
        let mut get_hash = |path: &str| reader.read_with(path, &NodeFileSystem);
        let mut options = DetectOptions {
            context: DetectorContext {
                root: root.path().to_owned(),
                scanned_at: Some(scanned_at.to_owned()),
            },
            root: root.path().to_owned(),
            repo_files: vec!["package.json".into()],
            cache,
            file_system: &NodeFileSystem,
            data_version: data_version.to_owned(),
            no_cache: false,
            get_file_hash: &mut get_hash,
            file_index: None,
        };
        read_current_detections(&detectors, &mut options).unwrap()
    };
    assert!(read(&mut cache).is_none());
    cache.set_detector_manifest(root.path(), &manifest).unwrap();
    let results = read(&mut cache).unwrap();
    assert_eq!(results.len(), 2);
    assert!(results[0].findings.is_empty());
    assert_eq!(results[1].findings, vec![low.clone(), high.clone()]);
    assert_eq!(results[1].unclassified.len(), 1);
    let cached = cached_repository_findings(
        root.path(),
        &detectors,
        &mut cache,
        scanned_at,
        data_version,
    )
    .unwrap()
    .unwrap();
    assert_eq!(cached.len(), 2);
    assert_eq!(cached[0].id, "error");
    assert_eq!(cached[1].id, "warn");
    std::fs::write(root.root.join("package.json"), "[]").unwrap();
    assert!(read(&mut cache).is_none());
    assert!(
        cached_repository_findings(
            root.path(),
            &detectors,
            &mut cache,
            scanned_at,
            data_version
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn fully_reused_per_file_entry_recreates_aggregate_cache_for_another_workspace() {
    let original = Scratch::new("per-file-original", &[("marker.txt", "same")]);
    let clone = Scratch::new("per-file-clone", &[("marker.txt", "same")]);
    let cache_dir = Scratch::new("per-file-cache", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let scans = Rc::new(Cell::new(0usize));
    let scans_clone = Rc::clone(&scans);
    let detector = TestDetector::new("cloned", Some(inputs(&["marker.txt"], &[])), move |_| {
        scans_clone.set(scans_clone.get() + 1);
        Ok(analysis(vec![finding("fixture:marker.txt", "marker.txt")]))
    });
    let data_version = "fixture";
    let initial = {
        let mut options = ScanOptions {
            cache: Some(&mut cache),
            data_version: Some(data_version.into()),
            ..Default::default()
        };
        scan_repository(original.path(), &[&detector], Some(&mut options)).unwrap()
    };
    let reused = {
        let mut options = ScanOptions {
            cache: Some(&mut cache),
            data_version: Some(data_version.into()),
            ..Default::default()
        };
        scan_repository(clone.path(), &[&detector], Some(&mut options)).unwrap()
    };
    assert_eq!(scans.get(), 1);
    assert_eq!(reused.findings, initial.findings);
    let manifest = cache
        .get_detector_manifest(
            clone.path(),
            "cloned",
            &detector_version(&detector).unwrap(),
            data_version,
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        manifest["findings"],
        serde_json::to_value(&reused.findings).unwrap()
    );
}

#[test]
fn detector_directory_with_long_slash_run_is_checked_in_linear_time() {
    let detector = TestDetector::new(
        "fixture",
        Some(inputs(
            &[],
            &[&format!("node_modules{}x", "/".repeat(100_000))],
        )),
        |_| Ok(analysis(Vec::new())),
    );
    let started = Instant::now();
    let disabled = should_disable_cache_for_detector(&detector);
    assert!(!disabled);
    assert!(started.elapsed().as_millis() < 1000);
}

#[test]
fn cached_manifest_that_does_not_exactly_match_files_reruns_detector() {
    let root = Scratch::new(
        "manifest-mismatch",
        &[("a.json", "{\"a\":1}"), ("b.json", "{\"b\":1}")],
    );
    let content_a = std::fs::read_to_string(root.root.join("a.json")).unwrap();
    let content_b = std::fs::read_to_string(root.root.join("b.json")).unwrap();
    let calls = Rc::new(Cell::new(0usize));
    let calls_clone = Rc::clone(&calls);
    let detector = TestDetector::new(
        "fixture",
        Some(inputs(&["a.json", "b.json"], &[])),
        move |context| {
            calls_clone.set(calls_clone.get() + 1);
            let mut names: Vec<String> = std::fs::read_dir(&context.root)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            Ok(analysis(
                names
                    .iter()
                    .map(|name| finding(&format!("fixture:{name}"), name))
                    .collect(),
            ))
        },
    )
    .with_version("1.0");
    let version = detector_version(&detector).unwrap();
    let cached = finding_value("cached:only", "fixture", "a.json");
    let cases = vec![
        (
            "length",
            vec![
                json!({"path": "a.json", "hash": compute_file_hash(&Value::String(content_a.clone())).unwrap()}),
            ],
        ),
        (
            "path",
            vec![
                json!({"path": "c.json", "hash": compute_file_hash(&Value::String(content_a.clone())).unwrap()}),
                json!({"path": "b.json", "hash": compute_file_hash(&Value::String(content_b.clone())).unwrap()}),
            ],
        ),
        (
            "hash",
            vec![
                json!({"path": "a.json", "hash": "deadbeef"}),
                json!({"path": "b.json", "hash": compute_file_hash(&Value::String(content_b.clone())).unwrap()}),
            ],
        ),
        (
            "some",
            vec![
                json!({"path": "a.json", "hash": compute_file_hash(&Value::String(content_a.clone())).unwrap()}),
                json!({"path": "a.json", "hash": compute_file_hash(&Value::String(content_a.clone())).unwrap()}),
            ],
        ),
    ];
    for (label, files) in cases {
        let cache_dir = Scratch::new(&format!("cache-mismatch-{label}"), &[]);
        let mut cache = ScanCache::new(cache_dir.path().to_owned());
        cache
            .set_detector_manifest(
                root.path(),
                &json!({
                    "detectorId": "fixture",
                    "detectorVersion": version,
                    "dataVersion": "test-data",
                    "files": files,
                    "findings": [cached],
                    "unclassified": []
                }),
            )
            .unwrap();
        calls.set(0);
        let result = {
            let mut options = ScanOptions {
                cache: Some(&mut cache),
                data_version: Some("test-data".into()),
                ..Default::default()
            };
            scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
        };
        assert_eq!(calls.get(), 1, "{label}");
        assert_eq!(
            result
                .findings
                .iter()
                .map(|finding| finding.location.path.as_str())
                .collect::<Vec<_>>(),
            vec!["a.json", "b.json"],
            "{label}"
        );
    }
}

#[test]
fn unchanged_files_come_from_per_file_cache_entries_when_no_manifest_matches() {
    let root = Scratch::new(
        "per-file-cache",
        &[("a.json", "{\"a\":1}"), ("b.json", "{\"b\":1}")],
    );
    let cache_dir = Scratch::new("cache-per-file", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let detector = TestDetector::new("fixture", Some(inputs(&["a.json", "b.json"], &[])), |_| {
        panic!("analyze must not run when every file is cached")
    })
    .with_version("1.0");
    let version = detector_version(&detector).unwrap();
    for path in ["a.json", "b.json"] {
        let content = std::fs::read_to_string(root.root.join(path)).unwrap();
        cache
            .set(&json!({
                "filePath": path,
                "fileHash": compute_file_hash(&Value::String(content)).unwrap(),
                "detectorId": "fixture",
                "detectorVersion": version,
                "dataVersion": "test-data",
                "findings": [finding_value(&format!("cached:{path}"), "fixture", path)],
                "unclassified": [{
                    "detector": "fixture",
                    "component": path,
                    "reference": "r",
                    "reason": "why",
                    "location": { "path": path }
                }]
            }))
            .unwrap();
    }
    let result = {
        let mut options = ScanOptions {
            cache: Some(&mut cache),
            data_version: Some("test-data".into()),
            ..Default::default()
        };
        scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
    };
    assert_eq!(
        result
            .findings
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        vec!["cached:a.json", "cached:b.json"]
    );
    assert_eq!(
        result
            .unclassified
            .unwrap()
            .references
            .iter()
            .map(|reference| reference.component.as_str())
            .collect::<Vec<_>>(),
        vec!["a.json", "b.json"]
    );
}

#[test]
fn only_changed_files_are_reparsed_then_all_changed_files_when_cache_is_stale() {
    let contents = [
        ("a.json", "{\"a\":1}"),
        ("b.json", "{\"b\":1}"),
        ("c.json", "{\"c\":1}"),
    ];
    let root = Scratch::new("partial", &contents);
    let cache_dir = Scratch::new("cache-partial", &[]);
    let mut cache = ScanCache::new(cache_dir.path().to_owned());
    let seen_roots = Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen_names = Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen_roots_clone = Rc::clone(&seen_roots);
    let seen_names_clone = Rc::clone(&seen_names);
    let detector = TestDetector::new(
        "fixture",
        Some(inputs(&["a.json", "b.json", "c.json"], &[])),
        move |context| {
            seen_roots_clone.borrow_mut().push(context.root.clone());
            let mut names: Vec<String> = std::fs::read_dir(&context.root)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            let mut result = analysis(
                names
                    .iter()
                    .map(|name| finding(&format!("fixture:{name}"), name))
                    .collect(),
            );
            result.unclassified = names
                .iter()
                .map(|name| offing::types::DetectorUnclassifiedReference {
                    component: name.clone(),
                    reference: "r".into(),
                    reason: "why".into(),
                    location: offing::types::SourceLocation {
                        path: name.clone(),
                        line: None,
                        column: None,
                        json_pointer: None,
                    },
                })
                .collect();
            seen_names_clone.borrow_mut().push(names);
            Ok(result)
        },
    )
    .with_version("1.0");
    let version = detector_version(&detector).unwrap();
    let scan = |cache: &mut ScanCache| {
        let mut options = ScanOptions {
            cache: Some(cache),
            data_version: Some("test-data".into()),
            ..Default::default()
        };
        scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
    };
    let first = scan(&mut cache);
    assert_eq!(*seen_roots.borrow(), vec![root.path().to_owned()]);
    assert_eq!(
        *seen_names.borrow(),
        vec![vec!["a.json", "b.json", "c.json"]]
    );
    assert_eq!(
        first
            .findings
            .iter()
            .map(|finding| finding.location.path.as_str())
            .collect::<Vec<_>>(),
        vec!["a.json", "b.json", "c.json"]
    );
    std::fs::write(root.root.join("b.json"), "{\"b\":2}").unwrap();
    std::fs::write(root.root.join("c.json"), "{\"c\":2}").unwrap();
    let second = scan(&mut cache);
    assert_ne!(seen_roots.borrow()[1], root.path());
    assert_eq!(seen_names.borrow()[1], vec!["b.json", "c.json"]);
    assert_eq!(
        second
            .findings
            .iter()
            .map(|finding| finding.location.path.as_str())
            .collect::<Vec<_>>(),
        vec!["a.json", "b.json", "c.json"]
    );
    assert_eq!(
        second
            .unclassified
            .unwrap()
            .references
            .iter()
            .map(|reference| reference.component.as_str())
            .collect::<Vec<_>>(),
        vec!["a.json", "b.json", "c.json"]
    );
    let entry_of = |cache: &mut ScanCache, path: &str, content: &str| {
        cache
            .get(&json!({
                "filePath": path,
                "fileHash": compute_file_hash(&Value::String(content.into())).unwrap(),
                "detectorId": "fixture",
                "detectorVersion": version,
                "dataVersion": "test-data"
            }))
            .unwrap()
            .unwrap()
    };
    let cached_a = entry_of(&mut cache, "a.json", contents[0].1);
    assert_eq!(cached_a["findings"][0]["location"]["path"], "a.json");
    assert_eq!(cached_a["unclassified"][0]["component"], "a.json");
    let cached_b = entry_of(&mut cache, "b.json", "{\"b\":2}");
    assert_eq!(cached_b["findings"][0]["location"]["path"], "b.json");
    assert_eq!(cached_b["unclassified"][0]["component"], "b.json");
    std::fs::write(root.root.join("a.json"), "{\"a\":2}").unwrap();
    std::fs::write(root.root.join("b.json"), "{\"b\":3}").unwrap();
    std::fs::write(root.root.join("c.json"), "{\"c\":3}").unwrap();
    let third = scan(&mut cache);
    assert_eq!(seen_roots.borrow()[2], root.path());
    assert_eq!(seen_names.borrow()[2], vec!["a.json", "b.json", "c.json"]);
    assert_eq!(third.findings.len(), 3);
    let rewritten_a = entry_of(&mut cache, "a.json", "{\"a\":2}");
    assert_eq!(rewritten_a["findings"][0]["location"]["path"], "a.json");
    assert_eq!(rewritten_a["unclassified"][0]["component"], "a.json");
}

#[test]
fn cross_file_detectors_name_the_ecosystem_detectors() {
    let ids: std::collections::BTreeSet<&str> = CROSS_FILE_DETECTORS.into_iter().collect();
    assert!(
        ids.len() >= 15,
        "expected at least 15 distinct cross-file detectors, got {}",
        ids.len()
    );
    for id in ["npm", "python", "go", "rust", "java"] {
        assert!(ids.contains(id), "missing cross-file detector: {id}");
    }
}

#[test]
fn cross_file_detector_reruns_against_repository_root_when_one_input_changes() {
    for detector_id in CROSS_FILE_DETECTORS {
        let root = Scratch::new(
            &format!("cross-file-{detector_id}"),
            &[("a.json", "{\"a\":1}"), ("b.json", "{\"b\":1}")],
        );
        let cache_dir = Scratch::new(&format!("cache-cross-{detector_id}"), &[]);
        let mut cache = ScanCache::new(cache_dir.path().to_owned());
        let roots_seen = Rc::new(std::cell::RefCell::new(Vec::new()));
        let roots_clone = Rc::clone(&roots_seen);
        let detector = TestDetector::new(
            detector_id,
            Some(inputs(&["a.json", "b.json"], &[])),
            move |context| {
                roots_clone.borrow_mut().push(context.root.clone());
                let mut names: Vec<String> = std::fs::read_dir(&context.root)
                    .unwrap()
                    .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                let mut result = analysis(
                    names
                        .iter()
                        .map(|name| finding(&format!("fixture:{name}"), name))
                        .collect(),
                );
                result.unclassified = names
                    .iter()
                    .map(|name| offing::types::DetectorUnclassifiedReference {
                        component: name.clone(),
                        reference: "r".into(),
                        reason: "why".into(),
                        location: offing::types::SourceLocation {
                            path: name.clone(),
                            line: None,
                            column: None,
                            json_pointer: None,
                        },
                    })
                    .collect();
                Ok(result)
            },
        )
        .with_version("1.0");
        let version = detector_version(&detector).unwrap();
        let first = {
            let mut options = ScanOptions {
                cache: Some(&mut cache),
                data_version: Some("test-data".into()),
                ..Default::default()
            };
            scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
        };
        assert_eq!(first.findings.len(), 2, "{detector_id}");
        std::fs::write(root.root.join("b.json"), "{\"b\":2}").unwrap();
        let second = {
            let mut options = ScanOptions {
                cache: Some(&mut cache),
                data_version: Some("test-data".into()),
                ..Default::default()
            };
            scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
        };
        assert_eq!(roots_seen.borrow()[1], root.path(), "{detector_id}");
        assert_eq!(
            second
                .findings
                .iter()
                .map(|finding| finding.location.path.as_str())
                .collect::<Vec<_>>(),
            vec!["a.json", "b.json"],
            "{detector_id}"
        );
        let entry_a = cache
            .get(&json!({
                "filePath": "a.json",
                "fileHash": compute_file_hash(&Value::String("{\"a\":1}".into())).unwrap(),
                "detectorId": detector_id,
                "detectorVersion": version,
                "dataVersion": "test-data"
            }))
            .unwrap()
            .unwrap();
        assert_eq!(entry_a["findings"][0]["location"]["path"], "a.json");
        assert_eq!(entry_a["unclassified"][0]["component"], "a.json");
    }
}

#[test]
fn wildcard_and_directory_input_declarations_resolve_through_file_index() {
    let root = Scratch::new(
        "input-index",
        &[
            ("app.config.json", "{}\n"),
            ("workflows/ci.yml", "name: ci\n"),
        ],
    );
    let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen_clone = Rc::clone(&seen);
    let detector = TestDetector::new(
        "fixture",
        Some(inputs(&["*.config.json"], &["workflows"])),
        move |context| {
            let names: Vec<String> = std::fs::read_dir(&context.root)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            *seen_clone.borrow_mut() = names;
            Ok(analysis(Vec::new()))
        },
    );
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap();
    assert!(
        seen.borrow()
            .iter()
            .any(|name| name == "app.config.json" || name == "workflows")
    );
}

#[test]
fn fingerprint_warm_hit_returns_cached_unclassified_without_rerunning_detector() {
    let root = Scratch::new("fingerprint-unclassified", &[("note.json", "{}\n")]);
    let cache_dir = Scratch::new("fingerprint-unclassified-cache", &[]);
    let runs = Rc::new(Cell::new(0usize));
    let runs_clone = Rc::clone(&runs);
    let detector = TestDetector::new("fixture", Some(inputs(&["note.json"], &[])), move |_| {
        runs_clone.set(runs_clone.get() + 1);
        Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: vec![offing::types::DetectorUnclassifiedReference {
                component: "note".into(),
                reference: "note.json".into(),
                reason: "fixture".into(),
                location: offing::types::SourceLocation {
                    path: "note.json".into(),
                    line: Some(1.0),
                    column: None,
                    json_pointer: None,
                },
            }],
        })
    });
    let scan = || {
        let mut options = ScanOptions {
            cache_directory: Some(cache_dir.path().to_owned()),
            data_version: Some("test-data".into()),
            scanned_at: Some("2026-01-01T00:00:00.000Z".into()),
            ..Default::default()
        };
        scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
    };
    let first = scan();
    assert_eq!(runs.get(), 1);
    assert_eq!(first.unclassified.as_ref().unwrap().count, 1.0);
    let second = scan();
    assert_eq!(runs.get(), 1);
    assert_eq!(second.unclassified.as_ref().unwrap().count, 1.0);
    assert_eq!(second.unclassified.unwrap().references[0].reason, "fixture");
}

#[test]
fn adding_a_file_invalidates_fingerprint_warm_path_and_reruns_detector() {
    let root = Scratch::new("fingerprint-add", &[("one.json", "{\"v\":1}")]);
    let cache_dir = Scratch::new("fingerprint-add-cache", &[]);
    let runs = Rc::new(Cell::new(0usize));
    let runs_clone = Rc::clone(&runs);
    let detector = TestDetector::new(
        "fixture",
        Some(inputs(&["one.json", "two.json"], &[])),
        move |_| {
            runs_clone.set(runs_clone.get() + 1);
            Ok(analysis(Vec::new()))
        },
    );
    let scan = || {
        let mut options = ScanOptions {
            cache_directory: Some(cache_dir.path().to_owned()),
            data_version: Some("test-data".into()),
            scanned_at: Some("2026-01-01T00:00:00.000Z".into()),
            ..Default::default()
        };
        scan_repository(root.path(), &[&detector], Some(&mut options)).unwrap()
    };
    scan();
    assert_eq!(runs.get(), 1);
    scan();
    assert_eq!(runs.get(), 1);
    std::fs::write(root.root.join("two.json"), "{\"v\":2}").unwrap();
    scan();
    assert_eq!(runs.get(), 2);
}

struct CountingFileSystem {
    reads: Cell<usize>,
}

impl ScanFileSystem for CountingFileSystem {
    fn read_directory(&self, path: &str) -> std::io::Result<Vec<DirectoryEntry>> {
        NodeFileSystem.read_directory(path)
    }
    fn read_bytes(&self, path: &str) -> std::io::Result<Vec<u8>> {
        self.reads.set(self.reads.get() + 1);
        Ok(path.as_bytes().to_vec())
    }
    fn read_text(&self, path: &str) -> std::io::Result<String> {
        NodeFileSystem.read_text(path)
    }
    fn size(&self, path: &str) -> std::io::Result<u64> {
        NodeFileSystem.size(path)
    }
    fn stat(&self, path: &str) -> std::io::Result<FileStat> {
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
fn scan_hash_cache_reuses_hash_and_evicts_oldest_entry() {
    let filesystem = CountingFileSystem {
        reads: Cell::new(0),
    };
    let mut reader = FileHashReader::new("/repo");
    let first = reader.read_with("a.ts", &filesystem).unwrap();
    assert_eq!(reader.read_with("a.ts", &filesystem).unwrap(), first);
    assert_eq!(filesystem.reads.get(), 1);
    for index in 0..5_000 {
        let _ = reader
            .read_with(&format!("f-{index}.ts"), &filesystem)
            .unwrap();
    }
    assert_eq!(filesystem.reads.get(), 5_001);
    let _ = reader.read_with("a.ts", &filesystem).unwrap();
    assert_eq!(filesystem.reads.get(), 5_002);
}

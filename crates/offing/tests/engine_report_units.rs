use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::ebb_data::configure_active_data;
use offing::port::engine::detect::EngineDetector;
use offing::port::engine::index::{ScanOptions, scan_repository};
use offing::port::engine::report::render_multi_scan_text;
use offing::port::required::CoreResult;
use offing::types::{
    DetectorContext, DetectorFinding, MultiScanResult, ScanResult, ScanResultSchemaVersion,
};
use serde_json::json;
use velella_ebb::types::domain::DataOrigin;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-report-{name}-{}-{id}", std::process::id()));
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

struct FixtureDetector;

impl EngineDetector for FixtureDetector {
    fn id(&self) -> &str {
        "fixture"
    }
    fn scan(&self, _context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        Ok(Vec::new())
    }
}

#[test]
fn data_warnings_are_reported_in_the_scan_diagnostics() {
    let cache = Scratch::new(
        "data-warning-cache",
        &[("data/active.json", r#"{"version":"not-a-version"}"#)],
    );
    let scan_cache = Scratch::new("data-warning-scan-cache", &[]);
    configure_active_data(Some(&json!({"cacheDirectory": cache.path()}))).unwrap();
    let root = Scratch::new("data-warning", &[]);
    let mut options = ScanOptions {
        no_cache: Some(true),
        cache_directory: Some(scan_cache.path().to_owned()),
        scanned_at: Some("2026-12-30T12:00:00.000Z".to_owned()),
        // Keep the scan from walking ancestors into a user's `.offing.json`.
        repository_settings: Some(json!({})),
        ..Default::default()
    };
    let result = scan_repository(root.path(), &[&FixtureDetector], Some(&mut options)).unwrap();
    assert_eq!(result.diagnostics.len(), 1, "{:?}", result.diagnostics);
    assert!(
        result.diagnostics[0].contains("does not name a valid version"),
        "{}",
        result.diagnostics[0]
    );
    assert_eq!(
        result.data.unwrap().source,
        DataOrigin::Bundled,
        "invalid active cache must fall back to bundled data"
    );
    configure_active_data(Some(&json!({"pinnedVersion": "bundled"}))).unwrap();
}

fn scan_result(path: &str) -> ScanResult {
    ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: path.to_owned(),
        scanned_at: "2026-01-01T00:00:00.000Z".to_owned(),
        identity: None,
        image: None,
        policy: None,
        findings: Vec::new(),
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

fn multi(projects: &[(&str, f64)]) -> MultiScanResult {
    serde_json::from_value(json!({
        "schemaVersion": "offing.multi-scan.v1",
        "projects": projects
            .iter()
            .map(|(path, findings)| json!({
                "path": path,
                "findings": findings,
                "result": scan_result(path),
            }))
            .collect::<Vec<_>>(),
        "total": {
            "projects": projects.len(),
            "findings": projects.iter().map(|(_, findings)| findings).sum::<f64>(),
        },
    }))
    .unwrap()
}

#[test]
fn multi_scan_text_uses_singular_and_plural_counts() {
    assert_eq!(
        render_multi_scan_text(&multi(&[])),
        "\nTotal: 0 findings across 0 projects"
    );
    assert_eq!(
        render_multi_scan_text(&multi(&[("/one", 0.0)])),
        "/one: 0 findings\n\nTotal: 0 findings across 1 project"
    );
    assert_eq!(
        render_multi_scan_text(&multi(&[("/one", 1.0)])),
        "/one: 1 finding\n\nTotal: 1 finding across 1 project"
    );
    assert_eq!(
        render_multi_scan_text(&multi(&[("/one", 1.0), ("/two", 2.0)])),
        "/one: 1 finding\n/two: 2 findings\n\nTotal: 3 findings across 2 projects"
    );
}

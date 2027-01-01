#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use offing::port::detectors::package_support::{SourceUsageBoundary, impact_for};
use offing::port::ebb_data::load_data_file;
use offing::port::required::{CoreResult, JsError};
use offing::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLanguage, SourceLocation, SourceUsage, SourceUsageAnalysis, SourceUsageContract,
    SourceUsageKind,
};
use serde_json::{Value, json};

pub struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    pub fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("offing-pkg-{label}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    pub fn with_files(label: &str, files: &[(&str, &str)]) -> Self {
        let repo = Self::new(label);
        repo.write(files);
        repo
    }

    pub fn path(&self) -> &str {
        self.path.to_str().unwrap()
    }

    pub fn root(&self) -> String {
        self.path().to_owned()
    }

    pub fn write(&self, files: &[(&str, &str)]) {
        for (name, contents) in files {
            let full = self.path.join(name);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(full, contents).unwrap();
        }
    }

    pub fn fixture(label: &str, relative: &str) -> Self {
        let repo = Self::new(label);
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(relative);
        copy_tree(&source, &repo.path);
        repo
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn copy_tree(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        let from = entry.path();
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&from, &target.join(&name));
        } else {
            let real = name.strip_suffix(".fixture").unwrap_or(&name);
            std::fs::copy(&from, target.join(real)).unwrap();
        }
    }
}

pub fn context(root: &str) -> DetectorContext {
    DetectorContext {
        root: root.to_owned(),
        scanned_at: None,
    }
}

pub fn registry_rules(name: &str) -> Vec<Value> {
    let data = load_data_file(&format!("registry/{name}.json")).unwrap();
    data.get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

pub fn summary_of(finding: &DetectorFinding) -> &str {
    &finding.summary
}

/// The baseline conformance guarantees for package detector fixtures: well-formed findings,
/// authoritative evidence, and bounded repository discovery.
pub fn assert_detector_conformance(root: &str, analysis: &DetectorAnalysis) {
    const VENDORED: [&str; 7] = [
        ".venv",
        "build",
        "dist",
        "node_modules",
        "target",
        "vendor",
        "venv",
    ];
    for finding in &analysis.findings {
        assert!(!finding.id.trim().is_empty(), "empty finding id");
        assert!(!finding.rule_id.trim().is_empty(), "empty rule id");
        assert!(!finding.title.trim().is_empty(), "empty title");
        assert!(!finding.summary.trim().is_empty(), "empty summary");
        let line = finding.location.line.unwrap_or(0.0);
        assert!(
            line >= 1.0 && line.fract() == 0.0,
            "{} needs a 1-based line",
            finding.id
        );
        assert!(
            finding.sources.iter().any(|source| {
                !source.title.trim().is_empty() && source.url.starts_with("https://")
            }),
            "{} links no authoritative HTTPS source",
            finding.id
        );
        let path = Path::new(&finding.location.path);
        assert!(path.is_relative(), "{} is not relative", finding.id);
        let segments: Vec<&str> = finding
            .location
            .path
            .split(['/', '\\'])
            .filter(|segment| !segment.is_empty())
            .collect();
        assert!(
            !segments.iter().any(|segment| VENDORED.contains(segment)),
            "{} came from a vendored directory",
            finding.id
        );
        let directories = segments.len().saturating_sub(1);
        assert!(
            directories <= 32,
            "{} exceeds the directory depth limit",
            finding.id
        );
        assert!(
            !segments.contains(&".."),
            "{} points outside the repository",
            finding.id
        );
        let full = Path::new(root).join(path);
        let metadata = std::fs::metadata(&full)
            .unwrap_or_else(|error| panic!("{} points to a missing file: {error}", finding.id));
        assert!(
            metadata.is_file(),
            "{} does not point to a file",
            finding.id
        );
        assert!(
            metadata.len() <= 1_000_000,
            "{} came from a file larger than the limit",
            finding.id
        );
    }
}

pub fn assert_deterministic_analysis(first: &DetectorAnalysis, second: &DetectorAnalysis) {
    assert_eq!(
        serde_json::to_value(first).unwrap(),
        serde_json::to_value(second).unwrap(),
        "two scans of the same fixture produced different ordered output"
    );
}

pub fn analysis_triplets(analysis: &DetectorAnalysis) -> Vec<(String, String, f64)> {
    analysis
        .findings
        .iter()
        .map(|finding| {
            (
                finding.rule_id.clone(),
                finding.location.path.clone(),
                finding.location.line.unwrap_or(0.0),
            )
        })
        .collect()
}

pub fn triple(finding: &DetectorFinding) -> (String, String, f64) {
    (
        finding.rule_id.clone(),
        finding.location.path.clone(),
        finding.location.line.unwrap_or(0.0),
    )
}

pub fn unclassified_paths(references: &[DetectorUnclassifiedReference]) -> Vec<&str> {
    references
        .iter()
        .map(|reference| reference.location.path.as_str())
        .collect()
}

#[derive(Default, Clone)]
pub struct TestBoundary {
    pub analyses: HashMap<String, Vec<SourceUsage>>,
    pub skips: Vec<String>,
    pub dynamic: Vec<Value>,
    pub python: HashMap<String, Value>,
}

impl TestBoundary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_usages(mut self, entries: &[(&str, Vec<SourceUsage>)]) -> Self {
        for (id, usages) in entries {
            self.analyses.insert((*id).to_owned(), usages.clone());
        }
        self
    }

    pub fn with_skips(mut self, skips: &[&str]) -> Self {
        self.skips = skips.iter().map(|skip| (*skip).to_owned()).collect();
        self
    }

    pub fn with_dynamic(mut self, dynamic: Vec<Value>) -> Self {
        self.dynamic = dynamic;
        self
    }
}

impl SourceUsageBoundary for TestBoundary {
    fn analyze(
        &self,
        _root: &str,
        contracts: &[SourceUsageContract],
        _options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>> {
        Ok(contracts
            .iter()
            .map(|contract| {
                let usages = self.analyses.get(&contract.id).cloned().unwrap_or_default();
                SourceUsageAnalysis {
                    contract_id: contract.id.clone(),
                    impact: impact_for(&usages),
                    usages,
                }
            })
            .collect())
    }

    fn analyze_with_skips(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<(Vec<SourceUsageAnalysis>, Vec<String>)> {
        Ok((self.analyze(root, contracts, options)?, self.skips.clone()))
    }

    fn find_php_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dynamic.clone())
    }

    fn analyze_python_file(
        &self,
        file: &Value,
        _contracts: &[SourceUsageContract],
    ) -> CoreResult<Option<Value>> {
        let path = file.get("path").and_then(Value::as_str).unwrap_or("");
        Ok(Some(
            self.python.get(path).cloned().unwrap_or_else(|| json!({})),
        ))
    }
}

pub struct TestMasking {
    pub lines: HashMap<String, String>,
}

impl TestMasking {
    pub fn identity() -> Self {
        Self {
            lines: HashMap::new(),
        }
    }

    pub fn new(entries: &[(&str, &str)]) -> Self {
        Self {
            lines: entries
                .iter()
                .map(|(raw, masked)| ((*raw).to_owned(), (*masked).to_owned()))
                .collect(),
        }
    }
}

impl offing::port::detectors::package_support::MaskingBoundary for TestMasking {
    fn mask_code_line(
        &self,
        line: &str,
        _language: SourceLanguage,
        _state: &mut Value,
    ) -> CoreResult<String> {
        Ok(self
            .lines
            .get(line)
            .cloned()
            .unwrap_or_else(|| line.to_owned()))
    }
}

pub fn usage_json(path: &str, line: f64, language: &str, kind: &str, symbol: &str) -> SourceUsage {
    serde_json::from_value(json!({
        "kind": kind,
        "language": language,
        "symbol": symbol,
        "location": {"path": path, "line": line},
        "excerpt": symbol,
    }))
    .unwrap()
}

pub fn empty_boundary() -> TestBoundary {
    TestBoundary::new()
}

pub fn error_text(error: JsError) -> String {
    error.message
}

pub fn source_location(path: &str, line: f64) -> SourceLocation {
    SourceLocation {
        path: path.to_owned(),
        line: Some(line),
        column: None,
        json_pointer: None,
    }
}

pub fn usage_kind_import() -> SourceUsageKind {
    SourceUsageKind::Import
}

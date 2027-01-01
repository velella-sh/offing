use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use offing::port::engine::detect::EngineDetector;
use offing::port::engine::discover::{
    build_scan_coverage, find_repositories, list_repository_files,
};
use offing::port::engine::index::{ScanOptions, scan_repository};
use offing::port::node_file_system::NodeFileSystem;
use offing::port::required::CoreResult;
use offing::types::{
    DetectorContext, DetectorFinding, DetectorInputs, DirectoryEntry, FileStat, ScanFileSystem,
};
use serde_json::json;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(name: &str, files: &[(&str, &str)], directories: &[&str]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "offing-discover-{name}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for directory in directories {
            std::fs::create_dir_all(root.join(directory)).unwrap();
        }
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

struct StubDetector {
    id: String,
    inputs: Option<DetectorInputs>,
    findings: Vec<DetectorFinding>,
}

impl StubDetector {
    fn new(id: &str, inputs: Option<DetectorInputs>) -> Self {
        Self {
            id: id.to_owned(),
            inputs,
            findings: Vec::new(),
        }
    }

    fn with_findings(mut self, findings: Vec<DetectorFinding>) -> Self {
        self.findings = findings;
        self
    }
}

impl EngineDetector for StubDetector {
    fn id(&self) -> &str {
        &self.id
    }

    fn inputs(&self) -> Option<&DetectorInputs> {
        self.inputs.as_ref()
    }

    fn scan(&self, _context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        Ok(self.findings.clone())
    }
}

fn inputs(
    file_names: &[&str],
    extensions: &[&str],
    directories: &[&str],
    source: &[&str],
) -> DetectorInputs {
    let optional = |values: &[&str]| {
        (!values.is_empty()).then(|| values.iter().map(|value| (*value).to_owned()).collect())
    };
    DetectorInputs {
        file_names: optional(file_names),
        extensions: optional(extensions),
        directories: optional(directories),
        source_extensions: optional(source),
    }
}

fn finding(path: &str) -> DetectorFinding {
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

struct AliasFileSystem {
    alias: String,
    target: String,
}

impl ScanFileSystem for AliasFileSystem {
    fn read_directory(&self, path: &str) -> std::io::Result<Vec<DirectoryEntry>> {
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
    fn stat(&self, path: &str) -> std::io::Result<FileStat> {
        NodeFileSystem.stat(path)
    }
    fn exists(&self, path: &str) -> std::io::Result<bool> {
        NodeFileSystem.exists(path)
    }
    fn real_path(&self, path: &str) -> std::io::Result<String> {
        if path == self.alias {
            Ok(self.target.clone())
        } else {
            NodeFileSystem.real_path(path)
        }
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
fn repository_listing_skips_cache_directory_addressed_by_alias() {
    let root = Scratch::new(
        "cache-exclusion",
        &[
            ("cache/entry.json", "{}"),
            ("scripts/index.js", ""),
            ("node_modules/ignore.js", ""),
        ],
        &[],
    );
    let cache = root.root.join("cache");
    let alias = root.root.join("cache-alias");
    let filesystem = AliasFileSystem {
        alias: alias.to_string_lossy().into_owned(),
        target: cache.to_string_lossy().into_owned(),
    };
    let alias_text = alias.to_string_lossy().into_owned();
    assert_eq!(
        list_repository_files(root.path(), &filesystem, Some(&alias_text)).unwrap(),
        vec!["scripts/index.js"]
    );
    assert_eq!(
        list_repository_files(root.path(), &filesystem, None).unwrap(),
        vec!["cache/entry.json", "scripts/index.js"]
    );
    assert_eq!(
        list_repository_files(root.path(), &NodeFileSystem, Some(&alias_text)).unwrap(),
        vec!["cache/entry.json", "scripts/index.js"]
    );
}

#[test]
fn coverage_names_ecosystems_and_files_matched_by_detector_inputs() {
    let root = Scratch::new(
        "coverage",
        &[
            ("package.json", "{}\n"),
            ("go.mod", "module example\n\ngo 1.22\n"),
        ],
        &[],
    );
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let go = StubDetector::new("go", Some(inputs(&["go.mod"], &[], &[], &[])));
    let detectors: Vec<&dyn EngineDetector> = vec![&npm, &go];
    let coverage =
        build_scan_coverage(root.path(), &detectors, &["Cargo.toml".into()], None, None).unwrap();
    assert_eq!(coverage.ecosystems, vec!["go", "npm"]);
    assert_eq!(coverage.files_read, vec!["go.mod", "package.json"]);
    assert_eq!(coverage.unsupported_files, vec!["Cargo.toml"]);
    assert_eq!(coverage.truncated, None);
    let result = scan_repository(root.path(), &detectors, None).unwrap();
    assert_eq!(
        result.coverage.as_ref().unwrap().ecosystems,
        vec!["go", "npm"]
    );
}

#[test]
fn coverage_walk_prefixes_detector_directory_with_long_slash_run_in_linear_time() {
    let root = Scratch::new("coverage-slashes", &[("package.json", "{}\n")], &[]);
    let directory = format!("vendor/{}x", "/".repeat(100_000));
    let detector = StubDetector::new(
        "fixture",
        Some(DetectorInputs {
            file_names: Some(vec!["package.json".into()]),
            extensions: None,
            directories: Some(vec![directory]),
            source_extensions: None,
        }),
    );
    let started = Instant::now();
    let coverage = build_scan_coverage(root.path(), &[&detector], &[], None, None).unwrap();
    assert!(started.elapsed().as_millis() < 1000);
    assert_eq!(coverage.ecosystems, vec!["fixture"]);
    assert_eq!(coverage.files_read, vec!["package.json"]);
}

#[cfg(unix)]
#[test]
fn unreadable_directory_does_not_crash_zero_finding_coverage_walk() {
    use std::os::unix::fs::PermissionsExt;
    let root = Scratch::new(
        "coverage-eacces",
        &[("package.json", "{}\n"), ("locked/hidden.json", "{}\n")],
        &[],
    );
    let locked = root.root.join("locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::read_dir(&locked).is_ok();
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let result = scan_repository(root.path(), &[&npm], None).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    if readable {
        return;
    }
    let coverage = result.coverage.unwrap();
    assert_eq!(coverage.ecosystems, vec!["npm"]);
    assert_eq!(coverage.files_read, vec!["package.json"]);
}

#[test]
fn zero_detector_coverage_walk_still_reports_unsupported_files() {
    let root = Scratch::new("coverage-none", &[], &[]);
    let coverage = build_scan_coverage(
        root.path(),
        &[],
        &["b.txt".into(), "a.txt".into(), "a.txt".into()],
        None,
        None,
    )
    .unwrap();
    assert_eq!(coverage.ecosystems, Vec::<String>::new());
    assert_eq!(coverage.files_read, Vec::<String>::new());
    assert_eq!(coverage.unsupported_files, vec!["a.txt", "a.txt", "b.txt"]);
}

#[test]
fn coverage_walk_with_detectors_sorts_and_deduplicates_unsupported_files() {
    let root = Scratch::new("coverage-unsupported", &[("package.json", "{}\n")], &[]);
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let coverage = build_scan_coverage(
        root.path(),
        &[&npm],
        &["b.txt".into(), "a.txt".into(), "a.txt".into()],
        None,
        None,
    )
    .unwrap();
    assert_eq!(coverage.ecosystems, vec!["npm"]);
    assert_eq!(coverage.files_read, vec!["package.json"]);
    assert_eq!(coverage.unsupported_files, vec!["a.txt", "b.txt"]);
}

#[test]
fn cle_coverage_counts_only_its_own_documents() {
    let root = Scratch::new(
        "coverage-cle",
        &[
            ("package.json", "{}\n"),
            ("cle.json", "{}\n"),
            ("a.ts", "export {};\n"),
            ("node_modules/cle.json", "{}\n"),
        ],
        &[],
    );
    let cle = StubDetector::new(
        "cle",
        Some(inputs(
            &["package.json", "cle.json"],
            &[],
            &["node_modules"],
            &[".ts"],
        )),
    );
    let coverage = build_scan_coverage(root.path(), &[&cle], &[], None, None).unwrap();
    assert_eq!(coverage.ecosystems, vec!["cle"]);
    assert_eq!(coverage.files_read, vec!["cle.json"]);
}

#[test]
fn detector_declaring_source_extensions_only_does_not_announce_ecosystem() {
    let root = Scratch::new("coverage-source-only", &[("a.ts", "export {};\n")], &[]);
    let source_only = StubDetector::new("fixture", Some(inputs(&[], &[], &[], &[".ts"])));
    let coverage = build_scan_coverage(root.path(), &[&source_only], &[], None, None).unwrap();
    assert_eq!(coverage.ecosystems, Vec::<String>::new());
    assert_eq!(coverage.files_read, Vec::<String>::new());
    assert_eq!(coverage.unsupported_files, Vec::<String>::new());
}

#[test]
fn directory_detector_keeps_extension_only_match_under_its_tree() {
    let root = Scratch::new(
        "coverage-directory",
        &[("other/x.json", "{}\n"), ("root.json", "{}\n")],
        &[],
    );
    let extension = StubDetector::new("extension", Some(inputs(&[], &[".json"], &[], &[])));
    let directory = StubDetector::new("directory", Some(inputs(&[], &[], &["other"], &[])));
    let coverage =
        build_scan_coverage(root.path(), &[&extension, &directory], &[], None, None).unwrap();
    assert_eq!(coverage.ecosystems, vec!["directory", "extension"]);
    assert_eq!(coverage.files_read, vec!["other/x.json", "root.json"]);
}

#[test]
fn detector_declaring_file_name_claims_it_under_any_directory() {
    let root = Scratch::new("coverage-named", &[("config/x.json", "{}\n")], &[]);
    let named = StubDetector::new("named", Some(inputs(&["x.json"], &[], &[], &[])));
    let coverage = build_scan_coverage(root.path(), &[&named], &[], None, None).unwrap();
    assert_eq!(coverage.ecosystems, vec!["named"]);
    assert_eq!(coverage.files_read, vec!["config/x.json"]);
}

#[test]
fn coverage_walk_skips_fixture_and_vendor_trees_and_visits_entries_in_binary_order() {
    let skipped = [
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
        "fixtures",
        "__fixtures__",
        "testdata",
    ];
    let mut files: Vec<(String, &str)> = vec![("package.json".into(), "{}\n")];
    for directory in skipped {
        files.push((format!("{directory}/package.json"), "{}\n"));
    }
    for directory in ["b", "a"] {
        files.push((format!("{directory}/package.json"), "{}\n"));
    }
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), *contents))
        .collect();
    let root = Scratch::new("coverage-skip", &borrowed, &[]);
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let coverage = build_scan_coverage(root.path(), &[&npm], &[], None, None).unwrap();
    assert_eq!(
        coverage.files_read,
        vec!["a/package.json", "b/package.json", "package.json"]
    );
}

#[test]
fn coverage_walk_from_missing_or_non_directory_root_reports_nothing() {
    let missing_root = Scratch::new("coverage-missing", &[], &[]);
    let missing = missing_root.root.join("does-not-exist");
    let file_root = Scratch::new("coverage-file-root", &[("root.txt", "text\n")], &[]);
    let file = file_root.root.join("root.txt");
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    for root in [missing, file] {
        let coverage =
            build_scan_coverage(&root.to_string_lossy(), &[&npm], &[], None, None).unwrap();
        assert_eq!(coverage.ecosystems, Vec::<String>::new());
        assert_eq!(coverage.files_read, Vec::<String>::new());
        assert_eq!(coverage.unsupported_files, Vec::<String>::new());
    }
}

#[test]
fn coverage_walk_reports_truncation_when_limit_reached_before_entry() {
    let first = Scratch::new("coverage-limit-start", &[], &["a"]);
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let coverage = build_scan_coverage(first.path(), &[&npm], &[], Some(1.0), None).unwrap();
    assert_eq!(coverage.ecosystems, Vec::<String>::new());
    assert_eq!(coverage.files_read, Vec::<String>::new());
    assert_eq!(coverage.unsupported_files, Vec::<String>::new());
    assert_eq!(coverage.truncated, Some(true));

    let second = Scratch::new(
        "coverage-limit-entries",
        &[("a.json", "{}\n"), ("b.json", "{}\n")],
        &[],
    );
    let coverage = build_scan_coverage(second.path(), &[&npm], &[], Some(1.0), None).unwrap();
    assert_eq!(coverage.ecosystems, Vec::<String>::new());
    assert_eq!(coverage.files_read, Vec::<String>::new());
    assert_eq!(coverage.unsupported_files, Vec::<String>::new());
    assert_eq!(coverage.truncated, Some(true));
}

#[test]
fn repository_scan_lists_repository_files_in_binary_order_and_skips_build_trees() {
    let skipped = [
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
    ];
    let mut files: Vec<(String, &str)> = vec![
        ("package.json".into(), "{}\n"),
        ("zeta.txt".into(), "z\n"),
        ("aardvark.json".into(), "{}\n"),
        ("beta/y.txt".into(), "y\n"),
        ("alpha/x.txt".into(), "x\n"),
    ];
    for directory in skipped {
        files.push((format!("{directory}/hidden.txt"), "hidden\n"));
    }
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), *contents))
        .collect();
    let root = Scratch::new("repository-files", &borrowed, &[]);
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])))
        .with_findings(vec![finding("package.json")]);
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let result = scan_repository(root.path(), &[&npm], Some(&mut options)).unwrap();
    assert_eq!(
        result.coverage.unwrap().files_read,
        vec![
            "aardvark.json",
            "alpha/x.txt",
            "beta/y.txt",
            "package.json",
            "zeta.txt"
        ]
    );
}

#[test]
fn scan_that_cannot_list_root_still_reports_empty_coverage() {
    let parent = Scratch::new("scan-missing", &[], &[]);
    let missing = parent.root.join("missing");
    let npm = StubDetector::new("npm", Some(inputs(&["package.json"], &[], &[], &[])));
    let mut options = ScanOptions {
        no_cache: Some(true),
        ..Default::default()
    };
    let result = scan_repository(&missing.to_string_lossy(), &[&npm], Some(&mut options)).unwrap();
    assert!(result.findings.is_empty());
    let coverage = result.coverage.unwrap();
    assert_eq!(coverage.ecosystems, Vec::<String>::new());
    assert_eq!(coverage.files_read, Vec::<String>::new());
    assert_eq!(coverage.unsupported_files, Vec::<String>::new());
}

#[test]
fn find_repositories_returns_each_immediate_git_repository_sorted_by_name() {
    let root = Scratch::new(
        "repositories",
        &[
            ("linked/.git", "gitdir: somewhere\n"),
            ("plain/keep", ""),
            ("stray.txt", "text\n"),
        ],
        &["zeta/.git", "alpha/.git"],
    );
    let expected: Vec<String> = ["alpha", "linked", "zeta"]
        .iter()
        .map(|name| root.root.join(name).to_string_lossy().into_owned())
        .collect();
    assert_eq!(find_repositories(root.path(), None).unwrap(), expected);
}

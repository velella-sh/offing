use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use offing::port::fix::codemods::shared::edits::{Edit, apply_edits, compose_patches, label_patch};
use offing::port::fix::codemods::shared::kubernetes_schema::{
    read_manifest, structural_api, structural_edits,
};
use offing::port::fix::codemods::{
    dockerfile_legacy, node_buffer, node_renames, packages, php_8, python_imp, python_renames,
    python_utcnow,
};
use offing::port::usage::tree_sitter::{Grammar, parse_source};
use offing::types::{FilePatch, Finding, ScanResult, ScanResultSchemaVersion};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const INPUTS: &str = include_str!("../../../rust/module-cases/codemod-language.inputs.json");

const OWNED_FIXERS: [&str; 7] = [
    "dockerfile-legacy",
    "node-buffer",
    "node-renames",
    "php-8",
    "python-imp",
    "python-renames",
    "python-utcnow",
];

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "offing-codemod-fixture-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn text(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn real_fixture_name(stored: &str) -> String {
    if !stored.ends_with(".fixture") {
        return stored.to_owned();
    }
    let stem = stored.trim_end_matches(".fixture");
    let renamed = stem
        .split('.')
        .map(|segment| {
            if segment == "image" {
                "Dockerfile"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join(".");
    if renamed.to_ascii_lowercase().contains("dockerfile") {
        renamed
    } else {
        stored.to_owned()
    }
}

fn collect_tree(
    root: &Path,
    directory: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let real = real_fixture_name(&name);
        let visible = format!("{prefix}{real}");
        if path.is_dir() {
            collect_tree(root, &path, &format!("{visible}/"), files);
        } else {
            let _ = root;
            files.insert(visible, std::fs::read(&path).unwrap());
        }
    }
}

fn read_tree(directory: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect_tree(directory, directory, "", &mut files);
    files
}

fn write_tree(root: &Path, files: &BTreeMap<String, Vec<u8>>) {
    for (name, bytes) in files {
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, bytes).unwrap();
    }
}

fn recorded_findings(corpus: &Value, fixer: &str, case_name: &str) -> Vec<Finding> {
    let id = format!("fixer-{fixer}-{case_name}");
    let entry = corpus
        .as_array()
        .and_then(|cases| {
            cases
                .iter()
                .find(|case| case.get("id").and_then(Value::as_str) == Some(id.as_str()))
        })
        .unwrap_or_else(|| panic!("missing recorded fixture input {id}"));
    entry["input"]
        .get("findings")
        .cloned()
        .unwrap_or_else(|| json!([]))
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|value| serde_json::from_value(value).unwrap())
        .collect()
}

fn scan_result(root: &str, findings: Vec<Finding>) -> ScanResult {
    ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: root.to_owned(),
        scanned_at: "2026-01-01T00:00:00.000Z".to_owned(),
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

fn refusal_value(finding: &Finding, reason: &str) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("ruleId".into(), json!(finding.rule_id));
    map.insert("path".into(), json!(finding.location.path));
    if let Some(line) = finding.location.line {
        if line.fract() == 0.0 {
            map.insert("line".into(), json!(line as i64));
        } else {
            map.insert("line".into(), json!(line));
        }
    }
    map.insert("reason".into(), json!(reason));
    Value::Object(map)
}

fn plan_fixer(fixer: &str, result: &ScanResult) -> (Vec<FilePatch>, Vec<Value>) {
    let mut refusals = Vec::new();
    let patches = {
        let mut refuse = |finding: &Finding, reason: &str| {
            let path = finding.location.path.clone();
            let line = finding.location.line.unwrap_or(0.0) as i64;
            refusals.push((
                path,
                line,
                finding.id.clone(),
                fixer.to_owned(),
                reason.to_owned(),
                refusal_value(finding, reason),
            ));
        };
        let planned = match fixer {
            "dockerfile-legacy" => dockerfile_legacy::plan_with_refuse(result, &mut refuse),
            "node-buffer" => node_buffer::plan_with_refuse(result, &mut refuse),
            "node-renames" => node_renames::plan_with_refuse(result, &mut refuse),
            "php-8" => php_8::plan_with_refuse(result, &mut refuse),
            "python-imp" => python_imp::plan_with_refuse(result, &mut refuse),
            "python-renames" => python_renames::plan_with_refuse(result, &mut refuse),
            "python-utcnow" => python_utcnow::plan_with_refuse(result, &mut refuse),
            other => panic!("unknown fixer {other}"),
        };
        planned.unwrap_or_else(|error| panic!("{fixer} plan failed: {error}"))
    };
    let mut labeled: Vec<_> = patches
        .iter()
        .map(|patch| label_patch(patch, fixer))
        .collect();
    labeled.sort_by(|left, right| left.path.cmp(&right.path));
    let patches = compose_patches(&labeled)
        .iter()
        .map(|patch| patch.patch())
        .collect();
    refusals.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then(left.1.cmp(&right.1))
            .then(left.2.cmp(&right.2))
            .then(left.3.cmp(&right.3))
            .then(left.4.cmp(&right.4))
    });
    (patches, refusals.into_iter().map(|item| item.5).collect())
}

fn plan_files(
    fixer: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> (TempRoot, Vec<FilePatch>, Vec<Value>) {
    let root = TempRoot::new(fixer);
    write_tree(&root.path, files);
    let result = scan_result(&root.text(), Vec::new());
    let (patches, refusals) = plan_fixer(fixer, &result);
    (root, patches, refusals)
}

fn plan_source(
    fixer: &str,
    path: &str,
    source: &str,
    findings: Vec<Finding>,
) -> (TempRoot, Vec<FilePatch>, Vec<Value>) {
    let root = TempRoot::new(fixer);
    let files = BTreeMap::from([(path.to_owned(), source.as_bytes().to_vec())]);
    write_tree(&root.path, &files);
    let result = scan_result(&root.text(), findings);
    let (patches, refusals) = plan_fixer(fixer, &result);
    (root, patches, refusals)
}

fn render_patches(patches: &[FilePatch]) -> String {
    patches
        .iter()
        .map(|patch| format!("{}\n", patch.diff))
        .collect()
}

fn git_apply(root: &Path, diff: &str, check_only: bool) {
    if diff.is_empty() {
        return;
    }
    let mut command = Command::new("git");
    command.current_dir(root).args([
        "-c",
        "core.autocrlf=false",
        "apply",
        "--no-index",
        "--whitespace=nowarn",
    ]);
    if check_only {
        command.arg("--check");
    }
    command
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, _) in std::env::vars() {
        if key.to_ascii_uppercase().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    if let Some(parent) = root.parent() {
        command.env("GIT_CEILING_DIRECTORIES", parent);
    }
    let mut child = command.spawn().expect("spawn git apply");
    {
        let mut stdin = child.stdin.take().expect("git apply stdin");
        stdin
            .write_all(diff.as_bytes())
            .expect("write git apply patch");
    }
    let output = child.wait_with_output().expect("wait for git apply");
    assert!(
        output.status.success(),
        "git apply{} failed: {}{}",
        if check_only { " --check" } else { "" },
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn apply_patches_in_root(root: &Path, patches: &[FilePatch]) {
    let diff = render_patches(patches);
    if diff.is_empty() {
        return;
    }
    git_apply(root, &diff, true);
    git_apply(root, &diff, false);
}

fn grammar_for_fixture(path: &str) -> Option<Grammar> {
    if path.ends_with(".js") {
        Grammar::parse("javascript")
    } else if path.ends_with(".ts") {
        Grammar::parse("typescript")
    } else if path.ends_with(".py") {
        Grammar::parse("python")
    } else {
        None
    }
}

fn assert_parses(path: &str, source: &str) {
    let Some(grammar) = grammar_for_fixture(path) else {
        return;
    };
    let tree = parse_source(grammar, source, None)
        .unwrap_or_else(|error| panic!("{path}: parse failed: {}", error.message))
        .unwrap_or_else(|| panic!("{path}: no parse tree"));
    assert!(!tree.root_node().has_error(), "{path} has parse errors");
}

#[test]
fn owned_fixtures_match_v019_conformance_gate() {
    let root = repository_root();
    let corpus: Value = serde_json::from_str(INPUTS).unwrap();
    let fixtures = root.join("tests/fixtures/codemods");
    for fixer in OWNED_FIXERS {
        let directory = fixtures.join(fixer);
        let mut cases: Vec<String> = std::fs::read_dir(&directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| directory.join(name).is_dir())
            .collect();
        cases.sort();
        for name in cases {
            let case = directory.join(&name);
            let before = read_tree(&case.join("before"));
            let after = read_tree(&case.join("after"));
            let expect: Value =
                serde_json::from_slice(&std::fs::read(case.join("expect.json")).unwrap()).unwrap();
            let findings = recorded_findings(&corpus, fixer, &name);
            let temp = TempRoot::new("conformance");
            write_tree(&temp.path, &before);
            let result = scan_result(&temp.text(), findings.clone());
            let (patches, refusals) = plan_fixer(fixer, &result);
            let (second_patches, second_refusals) = plan_fixer(fixer, &result);
            assert_eq!(
                patches, second_patches,
                "{fixer}/{name}: nondeterministic patches"
            );
            assert_eq!(
                refusals, second_refusals,
                "{fixer}/{name}: nondeterministic refusals"
            );
            assert_eq!(
                read_tree(&temp.path),
                before,
                "{fixer}/{name}: planning changed the fixture"
            );
            assert_eq!(
                Value::Array(refusals),
                expect["refusals"],
                "{fixer}/{name}: refusals differ from expect.json"
            );
            if let Some(sha) = expect.get("patchSha256").and_then(Value::as_str) {
                let rendered = render_patches(&patches);
                let digest = format!("{:x}", Sha256::digest(rendered.as_bytes()));
                assert_eq!(digest, sha, "{fixer}/{name}: patch snapshot hash");
            }
            apply_patches_in_root(&temp.path, &patches);
            assert_eq!(
                read_tree(&temp.path),
                after,
                "{fixer}/{name}: patched tree differs from after/"
            );
            for (path, bytes) in &after {
                assert_parses(path, std::str::from_utf8(bytes).unwrap());
            }
            let after_result = scan_result(&temp.text(), findings);
            let (after_patches, _) = plan_fixer(fixer, &after_result);
            assert!(
                after_patches.is_empty(),
                "{fixer}/{name}: plan after patch is not idempotent"
            );
            assert_eq!(
                read_tree(&temp.path),
                after,
                "{fixer}/{name}: planning changed the patched fixture"
            );
        }
    }
}

#[test]
fn node_buffer_maps_original_test_assertions() {
    let source = [
        "const one = new Buffer(5);",
        "const two = Buffer(\"hello\", \"utf8\");",
        "const big = Buffer(10n);",
        "const numeric = Buffer(5, 0, 2);",
        "const encoding = Buffer(\"hello\", 1);",
        "const array = Buffer([1, 2], 0);",
        "const template = Buffer(`hi ${name}`);",
        "",
    ]
    .join("\n");
    let (_root, patches, refusals) = plan_source("node-buffer", "index.js", &source, Vec::new());
    assert_eq!(patches.len(), 1);
    let added: Vec<&str> = patches[0]
        .diff
        .split('\n')
        .filter(|line| line.starts_with('+'))
        .map(|line| &line[1..])
        .collect();
    assert!(added.contains(&"const one = Buffer.alloc(5);"));
    assert!(added.contains(&"const two = Buffer.from(\"hello\", \"utf8\");"));
    let reasons: Vec<String> = refusals
        .iter()
        .map(|refusal| refusal["reason"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("BigInt literal"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("numeric form takes exactly one argument"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("second argument is not a string literal encoding"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("array form takes exactly one argument"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("substitutions"))
    );

    let refusals_root =
        repository_root().join("tests/fixtures/codemods/node-buffer/refusals/before");
    let files = BTreeMap::from([
        (
            "index.js".to_owned(),
            std::fs::read(refusals_root.join("index.js")).unwrap(),
        ),
        (
            "index.ts".to_owned(),
            std::fs::read(refusals_root.join("index.ts")).unwrap(),
        ),
    ]);
    let (_root, patches, refusals) = plan_files("node-buffer", &files);
    assert!(patches.is_empty());
    assert_eq!(refusals.len(), 9);
    let reasons: Vec<&str> = refusals
        .iter()
        .map(|refusal| refusal["reason"].as_str().unwrap())
        .collect();
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("an identifier"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("a binary expression"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("takes exactly one argument"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("substitutions"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("not a direct reference to `SlowBuffer`"))
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("constructed with `new`"))
    );
    assert_eq!(
        reasons
            .iter()
            .filter(|reason| reason.contains("TypeScript type assertion"))
            .count(),
        3
    );
}

#[test]
fn node_renames_maps_original_test_assertions() {
    let root = repository_root().join("tests/fixtures/codemods/node-renames");
    for extension in ["js", "ts"] {
        let before =
            std::fs::read_to_string(root.join(format!("syntax/before/index.{extension}"))).unwrap();
        let after =
            std::fs::read_to_string(root.join(format!("syntax/after/index.{extension}"))).unwrap();
        for (from, to) in [
            ("tmpDir", "tmpdir"),
            ("_makeLong", "toNamespacedPath"),
            ("currentId", "executionAsyncId"),
            ("triggerId", "triggerAsyncId"),
            ("Hash(\"sha256\")", "createHash(\"sha256\")"),
            (
                "Hmac(\"sha256\", \"secret\")",
                "createHmac(\"sha256\", \"secret\")",
            ),
        ] {
            assert!(before.contains(from));
            assert!(after.contains(to));
        }
        let files = BTreeMap::from([(format!("index.{extension}"), before.into_bytes())]);
        let (temp, patches, refusals) = plan_files("node-renames", &files);
        assert_eq!(patches.len(), 1);
        assert!(refusals.is_empty());
        apply_patches_in_root(&temp.path, &patches);
        let applied = std::fs::read(temp.path.join(format!("index.{extension}"))).unwrap();
        assert_eq!(applied, after.as_bytes());
        assert_parses(&format!("index.{extension}"), &after);
    }

    let refusals_root = root.join("refusals/before");
    let files = BTreeMap::from([
        (
            "index.js".to_owned(),
            std::fs::read(refusals_root.join("index.js")).unwrap(),
        ),
        (
            "index.ts".to_owned(),
            std::fs::read(refusals_root.join("index.ts")).unwrap(),
        ),
    ]);
    let (_temp, patches, refusals) = plan_files("node-renames", &files);
    assert!(patches.is_empty());
    assert_eq!(refusals.len(), 10);
    let reasons: Vec<&str> = refusals
        .iter()
        .map(|refusal| refusal["reason"].as_str().unwrap())
        .collect();
    assert_eq!(
        reasons
            .iter()
            .filter(|reason| reason.contains("local binding"))
            .count(),
        4
    );
    assert_eq!(
        reasons
            .iter()
            .filter(|reason| reason.contains("optional (`?.`)"))
            .count(),
        4
    );
    assert_eq!(
        reasons
            .iter()
            .filter(|reason| reason.contains("computed key"))
            .count(),
        2
    );
    assert!(
        refusals
            .iter()
            .all(|refusal| refusal["ruleId"] == "nodejs.symbol.os.tmpdir")
    );

    let (_temp, patches, refusals) = plan_source(
        "node-renames",
        "index.js",
        "const os = require(\"os\");\nconst tmp = os.tmpDir();",
        Vec::new(),
    );
    assert!(patches.is_empty());
    assert!(refusals.iter().any(|refusal| {
        refusal["reason"]
            .as_str()
            .unwrap()
            .contains("does not end with a newline")
    }));
}

#[test]
fn python_renames_maps_original_finding_test_assertions() {
    let finding = |source: &str,
                   no_position: bool,
                   line: Option<f64>,
                   column: Option<f64>|
     -> Finding {
        let location = if no_position {
            json!({"path": "app.py"})
        } else {
            json!({"path": "app.py", "line": line.unwrap(), "column": column.unwrap()})
        };
        let id = if no_position {
            "python.symbol.configparser.safeconfigparser:app.py".to_owned()
        } else {
            format!(
                "python.symbol.configparser.safeconfigparser:app.py:{}:{}",
                line.unwrap(),
                column.unwrap()
            )
        };
        serde_json::from_value(json!({
            "id": id,
            "ruleId": "python.symbol.configparser.safeconfigparser",
            "detector": "python",
            "title": "Configparser.SafeConfigParser has been removed",
            "summary": "",
            "severity": "high",
            "confidence": "exact",
            "location": location,
            "sources": [],
            "usages": [{
                "kind": "symbol",
                "language": "python",
                "symbol": "configparser.SafeConfigParser",
                "location": location,
                "excerpt": if no_position { "" } else { "parser = configparser.SafeConfigParser()" },
            }],
        }))
        .unwrap_or_else(|_| panic!("bad finding for {source}"))
    };

    let source = "import configparser\n\nparser = configparser.SafeConfigParser()\n";
    let (_temp, patches, refusals) = plan_source(
        "python-renames",
        "app.py",
        source,
        vec![finding(source, false, Some(3.0), Some(10.0))],
    );
    assert!(refusals.is_empty());
    assert_eq!(patches.len(), 1);
    assert!(
        patches[0]
            .diff
            .contains("+parser = configparser.ConfigParser()")
    );

    let (_temp, patches, refusals) = plan_source(
        "python-renames",
        "app.py",
        source,
        vec![finding(source, true, None, None)],
    );
    assert!(patches.is_empty());
    assert!(refusals.iter().any(|refusal| {
        refusal["reason"]
            .as_str()
            .unwrap()
            .contains("no line and column")
    }));

    let broken = "import configparser\n\ndef broken(:\n    configparser.SafeConfigParser()\n";
    let (_temp, patches, refusals) = plan_source(
        "python-renames",
        "app.py",
        broken,
        vec![finding(broken, false, Some(4.0), Some(5.0))],
    );
    assert!(patches.is_empty());
    assert!(refusals.iter().any(|refusal| {
        refusal["reason"]
            .as_str()
            .unwrap()
            .contains("syntax errors")
    }));
}

#[test]
fn crlf_and_non_ascii_fixture_paths_parse_after_rewrite() {
    let cases = [
        (
            "node-buffer",
            "index.js",
            "// 😀\r\nconst a = new Buffer(\"héllo\");\r\nconst b = Buffer(3);\r\n",
            "// 😀\r\nconst a = Buffer.from(\"héllo\");\r\nconst b = Buffer.alloc(3);\r\n",
        ),
        (
            "node-buffer",
            "index.ts",
            "// 😀\r\nconst a: Buffer = new Buffer(\"héllo\");\r\nconst b = Buffer(3);\r\n",
            "// 😀\r\nconst a: Buffer = Buffer.from(\"héllo\");\r\nconst b = Buffer.alloc(3);\r\n",
        ),
        (
            "node-renames",
            "index.ts",
            "import os = require(\"os\");\r\n// 😀\r\nconst x = os.tmpDir();\r\n",
            "import os = require(\"os\");\r\n// 😀\r\nconst x = os.tmpdir();\r\n",
        ),
        (
            "python-renames",
            "app.py",
            "import configparser\r\n# 😀\r\nparser = configparser.SafeConfigParser()\r\n",
            "import configparser\r\n# 😀\r\nparser = configparser.ConfigParser()\r\n",
        ),
    ];
    for (fixer, path, source, expected) in cases {
        let (temp, patches, refusals) = plan_source(fixer, path, source, Vec::new());
        assert!(refusals.is_empty(), "{fixer} {path}: {refusals:?}");
        assert_eq!(patches.len(), 1, "{fixer} {path}");
        apply_patches_in_root(&temp.path, &patches);
        let updated = std::fs::read(temp.path.join(path)).unwrap();
        assert_eq!(updated, expected.as_bytes(), "{fixer} {path}");
        let updated = std::str::from_utf8(&updated).unwrap();
        assert!(updated.contains("\r\n"), "{fixer} {path}: CRLF lost");
        assert_parses(path, updated);
    }
}

#[test]
fn bom_and_flow_document_start_preserve_offsets_and_outside_bytes() {
    let fixture = repository_root()
        .join("tests/fixtures/codemods/kubernetes/public-api-migrations/before/deployment.yml");
    let text = format!("\u{feff}{}", std::fs::read_to_string(&fixture).unwrap());
    let manifest = read_manifest(&text);
    let api = structural_api("extensions/v1beta1", "Deployment").unwrap();
    let edits = structural_edits(&manifest, 1, &api).unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!((edits[0].start, edits[0].end), (252, 252));
    let updated = apply_edits(&text, &edits);
    let before_units: Vec<u16> = text.encode_utf16().collect();
    let after_units: Vec<u16> = updated.encode_utf16().collect();
    let inserted: Vec<u16> = edits[0].replacement.encode_utf16().collect();
    assert_eq!(after_units[0], 0xfeff);
    assert_eq!(&after_units[..252], &before_units[..252]);
    assert_eq!(&after_units[252 + inserted.len()..], &before_units[252..]);

    let flow = "--- {apiVersion: policy/v1beta1, kind: PodDisruptionBudget, spec: {selector: {matchLabels: {app: example}}}}\n";
    let manifest = read_manifest(flow);
    let api = structural_api("policy/v1beta1", "PodDisruptionBudget").unwrap();
    assert_eq!(
        structural_edits(&manifest, 1, &api).unwrap(),
        Vec::<Edit>::new()
    );

    let flow_then_block = format!(
        "{flow}---\n{}",
        std::fs::read_to_string(repository_root().join(
            "tests/fixtures/codemods/kubernetes/public-api-migrations/before/deployment.yml"
        ))
        .unwrap()
    );
    let manifest = read_manifest(&flow_then_block);
    let api = structural_api("extensions/v1beta1", "Deployment").unwrap();
    let edits = structural_edits(&manifest, 3, &api).unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].start, 364);

    let deployment = std::fs::read_to_string(fixture).unwrap();
    let invalid_reason =
        "The Kubernetes resource at the finding no longer matches the parsed API version and kind.";
    for (text, line) in [
        (format!("--- {deployment}"), 1usize),
        (format!("---# note\n{deployment}"), 2usize),
    ] {
        let manifest = read_manifest(&text);
        assert_eq!(
            structural_edits(&manifest, line, &api),
            Err(invalid_reason.to_owned())
        );
    }

    let prefix = "---\nfoo: bar\n...\n\u{feff}---\n";
    let second_bom = format!("{prefix}{deployment}");
    let manifest = read_manifest(&second_bom);
    let edits = structural_edits(&manifest, 5, &api).unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!((edits[0].start, edits[0].end), (273, 273));
    let updated = apply_edits(&second_bom, &edits);
    let before_units: Vec<u16> = second_bom.encode_utf16().collect();
    let after_units: Vec<u16> = updated.encode_utf16().collect();
    let inserted: Vec<u16> = edits[0].replacement.encode_utf16().collect();
    assert!(updated.starts_with(prefix));
    assert_eq!(updated.chars().filter(|ch| *ch == '\u{feff}').count(), 1);
    assert_eq!(&after_units[..273], &before_units[..273]);
    assert_eq!(&after_units[273 + inserted.len()..], &before_units[273..]);
}

#[test]
fn package_parser_gate_covers_semver_jsonc_and_toml() {
    assert_eq!(
        packages::ranges::npm_range("^1.2.3", "vers:npm/>=2.0.0|<3").unwrap(),
        None
    );
    assert_eq!(
        packages::ranges::npm_range("^1.0.0", "vers:npm/^2.0.0").unwrap(),
        Some("^2.0.0".to_owned())
    );
    assert_eq!(
        packages::ranges::npm_range(">=1.0.0", "vers:npm/>=2.0.0|<3.0.0").unwrap(),
        Some(">=2.0.0 <3.0.0".to_owned())
    );
    assert_eq!(
        packages::ranges::npm_range("1.2.3", "vers:npm/2.0.0").unwrap(),
        Some("2.0.0".to_owned())
    );
    assert_eq!(
        packages::ranges::python_range(">=1.0,<2.0", "vers:pypi/>=2.0|<3.0", false).unwrap(),
        Some(">=2.0,<3.0".to_owned())
    );
    assert_eq!(
        packages::ranges::python_range(">= 1.0, < 2", "vers:pypi/>=2.0|<3.0", false).unwrap(),
        Some(">= 2.0, < 3.0".to_owned())
    );
    assert_eq!(
        packages::ranges::npm_range("^1.0.0", "vers:semver/>=2.0.0|<3").unwrap(),
        None
    );
    assert_eq!(
        packages::ranges::npm_range("^1.0.0", "vers:semver/^2.0.0").unwrap(),
        Some("^2.0.0".to_owned())
    );

    let invalid = packages::npm::npm_manifest_edit(
        "{\"x\":01,\"dependencies\":{\"a\":\"1\"}}",
        "a",
        "b",
        "vers:npm/^2",
    )
    .unwrap();
    assert_eq!(invalid, Err("The package.json is invalid.".to_owned()));
    for source in [
        "{\"x\":1.,\"dependencies\":{\"a\":\"1\"}}",
        "{\"x\":1e,\"dependencies\":{\"a\":\"1\"}}",
        "{\"x\":1e+,\"dependencies\":{\"a\":\"1\"}}",
        "{\"x\":-01,\"dependencies\":{\"a\":\"1\"}}",
        "{\"dependencies\":{\"a\":\"1\"}} /* trailing */\n",
        "{\"dependencies\":{\"a\":\"1\"}} // trailing\n",
        "\u{feff}{\"dependencies\":{\"a\":\"^1.0.0\",\"ü\":\"1\"}}\r\n",
        "{\"x\":\"\\q\",\"dependencies\":{\"a\":\"^1.0.0\"}}\n",
        "{'dependencies': {'a': '^1.0.0'}}\n",
    ] {
        assert_eq!(
            packages::npm::npm_manifest_edit(source, "a", "b", "vers:npm/^2").unwrap(),
            Err("The package.json is invalid.".to_owned()),
            "{source:?}"
        );
    }
    let valid = packages::npm::npm_manifest_edit(
        "{\"dependencies\":{\"a\":\"^1.0.0\"}}\r\n",
        "a",
        "b",
        "vers:npm/^2",
    )
    .unwrap();
    assert!(valid.is_ok());
    assert_eq!(
        packages::npm::npm_manifest_edit(
            "{\"dependencies\":{\"a\":\"^1.0.0\",\"a\":\"^1.1.0\"}}\n",
            "a",
            "b",
            "vers:npm/^2"
        )
        .unwrap(),
        Err(
            "The old package does not have one unambiguous direct dependency declaration."
                .to_owned()
        )
    );
    assert_eq!(
        packages::npm::npm_manifest_edit(
            "{\"dependencies\":{\"a\":\"^1\"},\"dependencies\":{\"a\":\"^2\"}}\n",
            "a",
            "b",
            "vers:npm/^2"
        )
        .unwrap(),
        Err("The package.json dependency sections are ambiguous.".to_owned())
    );

    let toml = packages::python::pyproject_manifest_edit(
        "[project]\r\n# 😀\r\ndependencies = [\"a==0.0\", \"other>=1\"]\r\n",
        "a",
        "b",
        "vers:pypi/2.0.0",
    )
    .unwrap();
    assert_eq!(toml, Ok(vec![Edit::new(34, 40, "b==2.0.0".to_owned())]));
    assert_eq!(
        packages::python::pyproject_manifest_edit("[project\n", "a", "b", "vers:pypi/1").unwrap(),
        Err("The pyproject.toml package declaration is missing or invalid.".to_owned())
    );
    assert_eq!(
        packages::python::pyproject_manifest_edit(
            "[project]\ndependencies = ['a==0.0']\ndependencies = ['other==1']\n",
            "a",
            "b",
            "vers:pypi/1"
        )
        .unwrap(),
        Err("The pyproject.toml package declaration is missing or invalid.".to_owned())
    );
    let script = packages::python::script_manifest_edit(
        "# /// script\r\n# dependencies = [\"a==1.0\"] # 😀\r\n# ///\r\nprint('héllo')\r\n",
        "a",
        "b",
        "vers:pypi/2.0.0",
    )
    .unwrap();
    assert!(script.is_ok());
}

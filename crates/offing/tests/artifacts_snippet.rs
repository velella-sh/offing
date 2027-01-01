mod artifacts_common;

use std::cell::RefCell;

use artifacts_common::{TempDir, assert_schema};
use offing::port::check_snippet::{
    CHECK_SNIPPET_SCHEMA_VERSION, MAX_SNIPPET_CONTENT_BYTES, MAX_SNIPPET_PATH_LENGTH,
    NO_FINDINGS_MESSAGE, SnippetInput, SnippetScanMode, check_snippet, describe_findings,
    snippet_input_problem,
};
use offing::port::required::JsError;
use offing::port::snippet_runtime::{
    SnippetProjectFile, go_target, java_target, snippet_runtime_summary,
    snippet_target_declarations,
};
use offing::port::snippet_symbols::{
    guard_findings, snippet_symbol_findings, symbol_finding, without_superseded,
};
use offing::types::{
    Confidence, EvidenceSource, Finding, ScanResult, ScanResultSchemaVersion, Severity,
    SourceLanguage, SourceLocation,
};
use serde_json::{Value, json};

fn source() -> EvidenceSource {
    EvidenceSource {
        title: "Source".into(),
        url: "https://example.test/source".into(),
        accessed_at: None,
        archive_url: None,
        archived_at: None,
        pointer: None,
    }
}

fn finding(id: &str, rule_id: &str, line: f64, column: Option<f64>) -> Finding {
    Finding {
        id: id.into(),
        rule_id: rule_id.into(),
        detector: "test".into(),
        title: "Title".into(),
        summary: "Summary.".into(),
        severity: Severity::Medium,
        confidence: Confidence::Exact,
        location: SourceLocation {
            path: "app.js".into(),
            line: Some(line),
            column,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: None,
        requires: None,
        deadline: None,
        support: None,
        sources: vec![source()],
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
fn snippet_input_problem_checks_paths_and_size() {
    assert_eq!(
        snippet_input_problem("/etc/hosts", "x").unwrap(),
        "path must be relative to the repository root, not absolute: /etc/hosts"
    );
    assert!(
        snippet_input_problem("C:\\tmp\\Dockerfile", "x")
            .unwrap()
            .contains("must be relative")
    );
    assert!(
        snippet_input_problem("../Dockerfile", "x")
            .unwrap()
            .contains("must stay inside")
    );
    assert!(
        snippet_input_problem("a/../../Dockerfile", "x")
            .unwrap()
            .contains("must stay inside")
    );
    assert!(
        snippet_input_problem(&"a".repeat(MAX_SNIPPET_PATH_LENGTH + 1), "x")
            .unwrap()
            .contains("256 characters")
    );
    assert!(
        snippet_input_problem("Dockerfile", &"x".repeat(MAX_SNIPPET_CONTENT_BYTES + 1))
            .unwrap()
            .contains("larger than")
    );
    assert_eq!(snippet_input_problem(".github/workflows/ci.yml", "x"), None);
    assert_eq!(
        snippet_input_problem("", "x").unwrap(),
        "path must be a non-empty repository-relative path."
    );
}

#[test]
fn describe_findings_adds_code_replacement_and_source() {
    let mut with_replacement = finding("b", "rule.b", 2.0, None);
    with_replacement.replacement = Some("use this".into());
    let without = finding("a", "rule.a", 1.0, None);
    let content = "  first line  \n  second line with spaces   \n";
    let described = describe_findings(&[with_replacement, without], content).unwrap();
    assert_eq!(described[0]["ruleId"], "rule.a");
    assert_eq!(described[0]["code"], "first line");
    assert_eq!(described[0]["replacement"], Value::Null);
    assert_eq!(described[0]["source"]["url"], "https://example.test/source");
    assert_eq!(described[1]["ruleId"], "rule.b");
    assert_eq!(described[1]["code"], "second line with spaces");
    assert_eq!(described[1]["replacement"], "use this");

    let long = format!("  {}  ", "x".repeat(300));
    let truncated = describe_findings(&[finding("c", "rule.c", 1.0, None)], &long).unwrap();
    assert_eq!(truncated[0]["code"].as_str().unwrap().len(), 240);

    let mut no_source = finding("d", "rule.d", 1.0, None);
    no_source.sources.clear();
    assert!(describe_findings(&[no_source], content).is_err());
}

#[test]
fn check_snippet_rejects_bad_input_and_runs_the_injected_scan() {
    let error = check_snippet(
        &SnippetInput {
            path: "../Dockerfile".into(),
            content: "x".into(),
            project: None,
        },
        None,
    )
    .unwrap_err();
    assert_eq!(error.name, "SnippetInputError");
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));

    let project_error = check_snippet(
        &SnippetInput {
            path: "Dockerfile".into(),
            content: "x".into(),
            project: Some(SnippetProjectFile {
                path: "../build.gradle".into(),
                content: String::new(),
            }),
        },
        None,
    )
    .unwrap_err();
    assert!(project_error.message.starts_with("Invalid project file:"));

    let deferred = check_snippet(
        &SnippetInput {
            path: "Dockerfile".into(),
            content: "FROM node:16\n".into(),
            project: None,
        },
        None,
    )
    .unwrap_err();
    assert!(
        deferred
            .message
            .contains("builtInDetectors is not wired yet")
    );

    let seen = RefCell::new(Vec::new());
    let scan = |root: &str| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(root).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "snippet temp directory is private");
        }
        let path = std::path::Path::new(root).join(".github/workflows/ci.yml");
        let exists = path.exists();
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        seen.borrow_mut()
            .push((root.to_owned(), exists, content.clone()));
        if content.contains("FAIL") {
            return Err(JsError::error("detector exploded"));
        }
        let mut result = empty_scan(root);
        if content.contains("checkout@v2") {
            let mut finding = finding(
                "github-actions.checkout.node12:path:4:8",
                "github-actions.checkout.node12",
                4.0,
                Some(8.0),
            );
            finding.location.path = ".github/workflows/ci.yml".into();
            finding.replacement = Some("actions/checkout@v5".into());
            result.findings.push(finding);
        }
        Ok(result)
    };
    let check = check_snippet(
        &SnippetInput {
            path: ".github/workflows/ci.yml".into(),
            content: "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v2\n".into(),
            project: None,
        },
        Some(SnippetScanMode::Override(&scan)),
    )
    .unwrap();
    assert_eq!(check["schemaVersion"], CHECK_SNIPPET_SCHEMA_VERSION);
    assert_eq!(check["path"], ".github/workflows/ci.yml");
    let findings = check["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["ruleId"], "github-actions.checkout.node12");
    assert_eq!(findings[0]["location"]["line"].as_f64(), Some(4.0));
    assert_eq!(findings[0]["code"], "- uses: actions/checkout@v2");
    assert_eq!(findings[0]["replacement"], "actions/checkout@v5");
    assert_eq!(findings[0]["source"]["url"], "https://example.test/source");
    assert_eq!(check["message"], "1 lifecycle finding in this snippet.");
    assert_schema("check-snippet.v1.schema.json", &check);
    {
        let seen = seen.borrow();
        assert!(seen[0].1, "snippet written at its relative path");
        assert!(seen[0].2.contains("checkout@v2"));
    }

    let error = check_snippet(
        &SnippetInput {
            path: ".github/workflows/ci.yml".into(),
            content: "FAIL".into(),
            project: None,
        },
        Some(SnippetScanMode::Override(&scan)),
    )
    .unwrap_err();
    assert!(error.message.contains("detector exploded"));
    let failed_root = seen.borrow().last().unwrap().0.clone();
    assert!(
        !std::path::Path::new(&failed_root).exists(),
        "temp directory removed"
    );
}

fn empty_scan(root: &str) -> ScanResult {
    ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: root.into(),
        scanned_at: "2026-01-01T00:00:00.000Z".into(),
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

#[test]
fn check_snippet_uses_the_no_findings_message_for_clean_scans() {
    let scan = |root: &str| Ok(empty_scan(root));
    let check = check_snippet(
        &SnippetInput {
            path: "package.json".into(),
            content: "{\"name\":\"app\"}\n".into(),
            project: None,
        },
        Some(SnippetScanMode::Override(&scan)),
    )
    .unwrap();
    assert_eq!(check["findings"], json!([]));
    assert_eq!(check["message"], NO_FINDINGS_MESSAGE);
}

#[test]
fn snippet_runtime_declarations_cover_go_java_and_dotnet() {
    let go = go_target("module example.com/demo\n\ngo 1.16\n").unwrap();
    assert_eq!(go.len(), 1);
    assert_eq!(go[0].declared, "1.16");
    assert_eq!(go[0].version, "1.16");
    assert_eq!(go[0].line, 3);
    assert!(
        go_target("module x\n\ngo 1.22\n\ngo 1.23\n")
            .unwrap()
            .is_empty()
    );

    let java =
        java_target("java { toolchain { languageVersion = JavaLanguageVersion.of(11) } }").unwrap();
    assert_eq!(java.len(), 1);
    assert_eq!(java[0].declared, "11");
    assert_eq!(java[0].line, 1);

    let project = SnippetProjectFile {
        path: "app.csproj".into(),
        content: "<Project><PropertyGroup><TargetFrameworks>net8.0;net9.0;netstandard2.0</TargetFrameworks></PropertyGroup></Project>".into(),
    };
    let dotnet = snippet_target_declarations(&SourceLanguage::Csharp, &project).unwrap();
    assert_eq!(dotnet.len(), 2);
    assert_eq!(dotnet[0].declared, "net8.0");
    assert_eq!(dotnet[1].declared, "net9.0");

    let rule = json!({
        "purl": "pkg:generic/golang",
        "vers": "vers:golang/>=1.16.0",
        "event": "deprecated"
    });
    let declarations = go;
    let summary = snippet_runtime_summary("go", &rule, "go.mod", &declarations)
        .unwrap()
        .unwrap();
    assert_eq!(
        summary,
        "Declared runtime targets: 1.16 at go.mod:3 (rule applies)."
    );

    let java_rule = json!({
        "purl": "pkg:generic/java",
        "vers": "vers:semver/>=15.0.0",
        "event": "removed"
    });
    let summary = snippet_runtime_summary("java", &java_rule, "server/build.gradle", &java)
        .unwrap()
        .unwrap();
    assert!(summary.contains("11 at server/build.gradle:1 (outside rule range)"));
    assert!(summary.ends_with("Removed from: 15.0.0."));
    assert!(
        snippet_runtime_summary("go", &rule, "go.mod", &[])
            .unwrap()
            .is_none()
    );
    assert!(
        snippet_runtime_summary("java", &rule, "go.mod", &java)
            .unwrap()
            .is_none()
    );
}

#[test]
fn guard_findings_and_symbol_findings_keep_attribution_and_summaries() {
    let rule = json!({
        "id": "go.api.io-ioutil.deprecated",
        "purl": "pkg:generic/golang",
        "vers": "vers:golang/>=1.16.0",
        "event": "deprecated",
        "title": "The io/ioutil package is deprecated",
        "summary": "Go 1.16 deprecated io/ioutil.",
        "severity": "medium",
        "replacement": "Use io or os.",
        "sources": [{ "title": "Go 1.16", "url": "https://go.dev/doc/go1.16" }],
        "usage": [{ "kind": "import", "language": "go", "module": "io/ioutil" }]
    });
    let project = SnippetProjectFile {
        path: "go.mod".into(),
        content: "module example.com/demo\n\ngo 1.16\n".into(),
    };
    let findings = guard_findings(
        "main.go",
        "package main\nimport \"io/ioutil\"\n",
        &SourceLanguage::Go,
        "go",
        std::slice::from_ref(&rule),
        Some(&project),
    )
    .unwrap();
    assert_eq!(findings.len(), 1);
    let guarded = &findings[0];
    assert_eq!(guarded.rule_id, "go.api.io-ioutil.deprecated");
    assert_eq!(guarded.detector, "go");
    assert_eq!(guarded.location.path, "main.go");
    assert_eq!(guarded.location.line, Some(2.0));
    assert!(
        guarded
            .summary
            .ends_with("Declared runtime targets: 1.16 at go.mod:3 (rule applies).")
    );
    assert_eq!(guarded.replacement.as_deref(), Some("Use io or os."));

    let java_rule = json!({
        "id": "java.api.nashorn.removed",
        "purl": "pkg:generic/java",
        "vers": "vers:semver/>=15.0.0",
        "event": "removed",
        "title": "Bundled Nashorn scripting is removed",
        "summary": "JDK 15 removed Nashorn.",
        "severity": "high",
        "sources": [{ "title": "JEP 372", "url": "https://openjdk.org/jeps/372" }],
        "usage": [{ "kind": "import", "language": "java", "module": "jdk.nashorn.api.scripting.NashornScriptEngineFactory" }]
    });
    let java_project = SnippetProjectFile {
        path: "server/build.gradle".into(),
        content: "java { toolchain { languageVersion = JavaLanguageVersion.of(11) } }".into(),
    };
    let findings = guard_findings(
        "Main.java",
        "import jdk.nashorn.api.scripting.NashornScriptEngineFactory;\n",
        &SourceLanguage::Java,
        "java",
        &[java_rule],
        Some(&java_project),
    )
    .unwrap();
    assert_eq!(findings.len(), 1);
    assert!(findings[0]
        .summary
        .contains("Declared runtime targets: 11 at server/build.gradle:1 (outside rule range). Removed from: 15.0.0."));

    let symbol = symbol_finding(
        &rule,
        &SourceLocation {
            path: "main.go".into(),
            line: Some(2.0),
            column: Some(8.0),
            json_pointer: None,
        },
        "go",
    )
    .unwrap();
    assert_eq!(symbol.id, "go.api.io-ioutil.deprecated:main.go:2:8");
    assert_eq!(symbol.detector, "go");

    let mut kept = finding("a", "m", 1.0, Some(2.0));
    kept.location.path = "p".into();
    let mut removed = finding("m.removed:p:1:2", "m.removed", 1.0, Some(2.0));
    removed.location.path = "p".into();
    let filtered = without_superseded(&[kept.clone(), removed]);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].rule_id, "m.removed");

    let js = snippet_symbol_findings("src/app.ts", "new Buffer(8);\n", None, None).unwrap();
    assert!(
        js.iter()
            .any(|finding| finding.rule_id == "nodejs.symbol.buffer.constructor"),
        "got {:?}",
        js.iter()
            .map(|finding| &finding.rule_id)
            .collect::<Vec<_>>()
    );
}

#[test]
fn check_snippet_normal_path_adds_symbol_findings_and_override_skips_them() {
    let scan = |root: &str| Ok(empty_scan(root));
    let snippet = SnippetInput {
        path: "src/app.ts".into(),
        content: "new Buffer(8);\n".into(),
        project: None,
    };
    let normal = check_snippet(&snippet, Some(SnippetScanMode::Normal(&scan))).unwrap();
    let findings = normal["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding["ruleId"] == "nodejs.symbol.buffer.constructor"),
        "got {findings:?}"
    );
    let symbol = findings
        .iter()
        .find(|finding| finding["ruleId"] == "nodejs.symbol.buffer.constructor")
        .unwrap();
    assert_eq!(symbol["location"]["path"], "src/app.ts");
    assert_eq!(symbol["location"]["line"].as_f64(), Some(1.0));
    assert_eq!(symbol["code"], "new Buffer(8);");
    assert!(
        symbol["source"]["url"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
    assert!(
        symbol["replacement"]
            .as_str()
            .unwrap()
            .contains("Buffer.alloc")
    );
    assert_eq!(normal["message"], "1 lifecycle finding in this snippet.");
    assert_schema("check-snippet.v1.schema.json", &normal);

    let overridden = check_snippet(&snippet, Some(SnippetScanMode::Override(&scan))).unwrap();
    assert_eq!(overridden["findings"], json!([]));
    assert_eq!(overridden["message"], NO_FINDINGS_MESSAGE);
}

#[test]
fn check_snippet_paths_are_validated_with_injected_scans() {
    let temp = TempDir::new("snippet-missing");
    let scan = |root: &str| {
        let path = std::path::Path::new(root).join("nested/app.js");
        assert!(path.exists());
        Ok(empty_scan(root))
    };
    let check = check_snippet(
        &SnippetInput {
            path: "nested/app.js".into(),
            content: "console.log('x');\n".into(),
            project: None,
        },
        Some(SnippetScanMode::Override(&scan)),
    )
    .unwrap();
    assert_eq!(check["path"], "nested/app.js");
    assert!(!temp.path().join("nested/app.js").exists());
}

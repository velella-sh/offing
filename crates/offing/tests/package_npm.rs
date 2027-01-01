mod package_common;

use offing::port::detectors::npm;
use offing::types::DetectorAnalysis;
use package_common::{
    TempRepo, TestBoundary, TestMasking, analysis_triplets, assert_detector_conformance,
    assert_deterministic_analysis, context, empty_boundary, summary_of, triple, usage_json,
};
use serde_json::json;

fn npm_rules() -> npm::index::NpmRules {
    npm::index::load_all_rules().unwrap()
}

fn analyze(root: &str, rules: &npm::index::NpmRules, boundary: &TestBoundary) -> DetectorAnalysis {
    let masking = TestMasking::identity();
    npm::index::analyze_with_rules(&context(root), rules, boundary, &masking).unwrap()
}

#[test]
fn npm_reports_node_ranges_and_deprecated_packages_from_package_lock() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-basic",
        &[
            (
                "package.json",
                "{\n  \"engines\": { \"node\": \"^20.0.0\" },\n  \"dependencies\": { \"request\": \"^2.88.0\" },\n  \"devDependencies\": { \"node-sass\": \"^9.0.0\" }\n}\n",
            ),
            (
                "package-lock.json",
                "{\n  \"lockfileVersion\": 3,\n  \"packages\": {\n    \"node_modules/request\": { \"version\": \"2.88.2\" },\n    \"node_modules/node-sass\": { \"version\": \"9.0.0\" }\n  }\n}\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 4);
    assert!(summary_of(&analysis.findings[0]).contains("Node.js 20"));
    assert_eq!(
        serde_json::to_value(analysis.findings[0].severity).unwrap(),
        json!("medium")
    );
    let request = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.request.deprecated")
        .unwrap();
    assert!(summary_of(request).contains("resolved: 2.88.2"));
    let sass_eol = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.node-sass.eol")
        .unwrap();
    assert!(summary_of(sass_eol).contains("resolved: 9.0.0"));
    let sass_deprecated = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.node-sass.deprecated")
        .unwrap();
    assert!(summary_of(sass_deprecated).contains("resolved: 9.0.0"));
}

#[test]
fn npm_fixtures_satisfy_detector_conformance() {
    let rules = npm_rules();
    for (label, path) in [
        ("types-positive", "tests/fixtures/npm/types-stubs/positive"),
        ("types-negative", "tests/fixtures/npm/types-stubs/negative"),
        (
            "sass-positive",
            "tests/fixtures/npm/node-sass-deprecated/positive",
        ),
        (
            "sass-negative",
            "tests/fixtures/npm/node-sass-deprecated/negative",
        ),
        ("bun-match", "tests/fixtures/npm/bun-package-manager/match"),
        ("bun-clean", "tests/fixtures/npm/bun-package-manager/clean"),
        ("engines-positive", "tests/fixtures/nodejs/engines/positive"),
        ("engines-negative", "tests/fixtures/nodejs/engines/negative"),
    ] {
        let repo = TempRepo::fixture(&format!("npm-conformance-{label}"), path);
        let first = analyze(repo.path(), &rules, &empty_boundary());
        let second = analyze(repo.path(), &rules, &empty_boundary());
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }
}

#[test]
fn npm_reads_pinned_runtimes_with_higher_severity() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-pins",
        &[
            ("package.json", "{ \"volta\": { \"node\": \"18.20.0\" } }\n"),
            (".nvmrc", "20\n"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 2);
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| { serde_json::to_value(finding.severity).unwrap() == json!("high") })
    );
    let mut paths: Vec<&str> = analysis
        .findings
        .iter()
        .map(|finding| finding.location.path.as_str())
        .collect();
    paths.sort();
    assert_eq!(paths, vec![".nvmrc", "package.json"]);
}

#[test]
fn npm_discovers_resolved_versions_in_pnpm_and_yarn_lockfiles() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-locks",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\",\"left-pad\":\"^1.3.0\"}}\n",
            ),
            (
                "pnpm-lock.yaml",
                "lockfileVersion: '9.0'\npackages:\n  request@2.88.2: {}\n",
            ),
            ("yarn.lock", "left-pad@^1.3.0:\n  version \"1.3.0\"\n"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 2);
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.summary.contains("resolved: 2.88.2"))
    );
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.summary.contains("resolved: 1.3.0"))
    );
}

#[test]
fn npm_supported_node_and_transitive_only_packages_are_quiet() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-quiet",
        &[
            ("package.json", "{\"engines\":{\"node\":\">=22\"}}\n"),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/request\":{\"version\":\"2.88.2\"}}}\n",
            ),
        ],
    );
    assert!(
        analyze(repo.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
}

#[test]
fn npm_types_stub_and_node_sass_rules_respect_versions_and_fixtures() {
    let rules = npm_rules();
    for (version, affected) in [("8.1.0", false), ("9.0.0", true)] {
        let repo = TempRepo::with_files(
            "npm-stub-version",
            &[
                (
                    "package.json",
                    &format!("{{\"dependencies\":{{\"@types/glob\":\"^{version}\"}}}}\n"),
                ),
                (
                    "package-lock.json",
                    &format!(
                        "{{\"lockfileVersion\":3,\"packages\":{{\"node_modules/@types/glob\":{{\"version\":\"{version}\"}}}}}}\n"
                    ),
                ),
            ],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert_eq!(
            analysis
                .findings
                .iter()
                .any(|finding| finding.rule_id == "npm.package.types.glob.deprecated"),
            affected,
            "{version}"
        );
    }

    let positive = TempRepo::fixture(
        "npm-types-positive",
        "tests/fixtures/npm/types-stubs/positive",
    );
    let analysis = analyze(positive.path(), &rules, &empty_boundary());
    let stubs: Vec<&str> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id.starts_with("npm.package.types."))
        .map(|finding| finding.rule_id.as_str())
        .collect();
    assert_eq!(stubs, vec!["npm.package.types.glob.deprecated"]);
    let negative = TempRepo::fixture(
        "npm-types-negative",
        "tests/fixtures/npm/types-stubs/negative",
    );
    let analysis = analyze(negative.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| !finding.rule_id.starts_with("npm.package.types."))
    );

    let positive = TempRepo::fixture(
        "npm-sass-positive",
        "tests/fixtures/npm/node-sass-deprecated/positive",
    );
    let analysis = analyze(positive.path(), &rules, &empty_boundary());
    assert!(analysis.findings.iter().any(|finding| finding.rule_id
        == "npm.package.node-sass.deprecated"
        && finding.location.path == "package.json"));
    let negative = TempRepo::fixture(
        "npm-sass-negative",
        "tests/fixtures/npm/node-sass-deprecated/negative",
    );
    let analysis = analyze(negative.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.rule_id != "npm.package.node-sass.deprecated")
    );

    let unpublished = TempRepo::with_files(
        "npm-sass-unpublished",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"node-sass\":\"^99.0.0\"}}\n",
            ),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/node-sass\":{\"version\":\"99.0.0\"}}}\n",
            ),
        ],
    );
    let analysis = analyze(unpublished.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.rule_id != "npm.package.node-sass.deprecated")
    );
}

#[test]
fn npm_declared_ranges_use_semver_and_respect_resolved_versions() {
    let rules = npm_rules();
    for (range, affected) in [
        ("^8.1.0", false),
        ("^9.0.0", true),
        ("*", true),
        ("workspace:*", false),
    ] {
        let repo = TempRepo::with_files(
            "npm-range",
            &[(
                "package.json",
                &format!("{{\"dependencies\":{{\"@types/glob\":\"{range}\"}}}}\n"),
            )],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert_eq!(
            analysis
                .findings
                .iter()
                .any(|finding| finding.rule_id == "npm.package.types.glob.deprecated"),
            affected,
            "{range}"
        );
    }
    for (range, affected) in [
        ("0.12.0", true),
        ("0.1.0-beta2 || >=1", false),
        ("0.1.0-beta2 || 0.12.0", true),
    ] {
        let repo = TempRepo::with_files(
            "npm-antd",
            &[(
                "package.json",
                &format!("{{\"dependencies\":{{\"antd\":\"{range}\"}}}}\n"),
            )],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert_eq!(
            analysis
                .findings
                .iter()
                .any(|finding| finding.rule_id == "npm.package.antd.major-0.deprecated"),
            affected,
            "{range}"
        );
    }
    let repo = TempRepo::with_files(
        "npm-broad",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"@types/glob\":\"*\"}}\n",
            ),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/@types/glob\":{\"version\":\"8.1.0\"}}}\n",
            ),
        ],
    );
    assert!(
        analyze(repo.path(), &rules, &empty_boundary())
            .findings
            .iter()
            .all(|finding| finding.rule_id != "npm.package.types.glob.deprecated")
    );
}

#[test]
fn npm_declaration_lines_and_peer_dependencies() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-lines",
        &[(
            "package.json",
            "{\n  \"overrides\": {\n    \"request\": \"2.88.2\"\n  },\n  \"dependencies\": {\n    \"request\": \"^2.88.0\"\n  },\n  \"devDependencies\": {\n    \"request\": \"^2.88.0\"\n  }\n}\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let requests: Vec<&offing::types::DetectorFinding> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id == "npm.package.request.deprecated")
        .collect();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].location.line, Some(9.0));
    assert!(
        requests[0]
            .summary
            .contains("declared in devDependencies as ^2.88.0")
    );

    for range in ["*", "^8.0.0 || ^9.0.0"] {
        let repo = TempRepo::with_files(
            "npm-peer",
            &[
                (
                    "package.json",
                    &format!("{{\"peerDependencies\":{{\"@types/glob\":\"{range}\"}}}}\n"),
                ),
                (
                    "package-lock.json",
                    "{\"lockfileVersion\":3,\"packages\":{\"node_modules/@types/glob\":{\"version\":\"9.0.0\"}}}\n",
                ),
            ],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert!(
            analysis
                .findings
                .iter()
                .all(|finding| finding.rule_id != "npm.package.types.glob.deprecated")
        );
    }

    let repo = TempRepo::with_files(
        "npm-dep-peer",
        &[(
            "package.json",
            "{\n  \"peerDependencies\": {\n    \"@types/glob\": \"*\"\n  },\n  \"dependencies\": {\n    \"@types/glob\": \"^9.0.0\"\n  }\n}\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let glob: Vec<&offing::types::DetectorFinding> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id == "npm.package.types.glob.deprecated")
        .collect();
    assert_eq!(glob.len(), 1);
    assert_eq!(glob[0].location.line, Some(6.0));
    assert!(
        glob[0]
            .summary
            .contains("declared in dependencies as ^9.0.0")
    );
}

#[test]
fn npm_scheduled_node_lines_report_only_staying_declarations() {
    let rules = npm_rules();
    for value in ["22", "22.x", "^22.1.0", "~22.4.0", ">=22.0.0 <23"] {
        let repo = TempRepo::with_files(
            "npm-scheduled",
            &[(
                "package.json",
                &format!("{{\"engines\":{{\"node\":\"{value}\"}}}}\n"),
            )],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        let reported: Vec<&offing::types::DetectorFinding> = analysis
            .findings
            .iter()
            .filter(|finding| finding.rule_id == "nodejs.runtime.eol-22")
            .collect();
        assert_eq!(reported.len(), 1, "{value}");
        assert_eq!(
            serde_json::to_value(reported[0].severity).unwrap(),
            json!("low"),
            "{value}"
        );
        assert_eq!(
            reported[0].deadline.as_deref(),
            Some("2027-04-30"),
            "{value}"
        );
    }
    let repo = TempRepo::with_files(
        "npm-scheduled-pin",
        &[("package.json", "{}\n"), (".nvmrc", "v22.11.0\n")],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| (
                serde_json::to_value(finding.severity).unwrap(),
                finding.location.path.as_str()
            ))
            .collect::<Vec<_>>(),
        vec![(json!("low"), ".nvmrc")]
    );
    for value in [">=22", ">=22.0.0", "^20 || ^22", ">=20", "24", "*"] {
        let repo = TempRepo::with_files(
            "npm-not-scheduled",
            &[(
                "package.json",
                &format!("{{\"engines\":{{\"node\":\"{value}\"}}}}\n"),
            )],
        );
        assert!(
            analyze(repo.path(), &rules, &empty_boundary())
                .findings
                .iter()
                .all(|finding| finding.rule_id != "nodejs.runtime.eol-22"),
            "{value}"
        );
    }
    let repo = TempRepo::with_files(
        "npm-floor",
        &[("package.json", "{\"engines\":{\"node\":\">=23\"}}\n")],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect::<Vec<_>>(),
        vec!["nodejs.runtime.eol-23", "nodejs.runtime.eol-25"]
    );
}

#[test]
fn npm_package_manager_fixtures_and_engines_fixtures() {
    let rules = npm_rules();
    let matched = TempRepo::fixture(
        "npm-bun-match",
        "tests/fixtures/npm/bun-package-manager/match",
    );
    let analysis = analyze(matched.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "deno.bun.runtime.eol-1.0".to_owned(),
            "package.json".to_owned(),
            3.0
        )]
    );
    assert!(summary_of(&analysis.findings[0]).starts_with("packageManager pins bun 1.0.0."));
    let clean = TempRepo::fixture(
        "npm-bun-clean",
        "tests/fixtures/npm/bun-package-manager/clean",
    );
    assert!(
        analyze(clean.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );

    for package_manager in [
        json!("pnpm@1.0.0"),
        json!({"name":"bun","version":"1.0.0"}),
        json!("bun@^1.0.0"),
        json!("bun@latest"),
    ] {
        let repo = TempRepo::with_files(
            "npm-pm-other",
            &[(
                "package.json",
                &format!("{{\"packageManager\":{}}}\n", package_manager),
            )],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert!(analysis.findings.is_empty(), "{package_manager}");
        assert!(analysis.unclassified.is_empty(), "{package_manager}");
    }

    let positive = TempRepo::fixture(
        "npm-engines-positive",
        "tests/fixtures/nodejs/engines/positive",
    );
    let analysis = analyze(positive.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "nodejs.runtime.eol-18".to_owned(),
            "package.json".to_owned(),
            5.0
        )]
    );
    let negative = TempRepo::fixture(
        "npm-engines-negative",
        "tests/fixtures/nodejs/engines/negative",
    );
    let analysis = analyze(negative.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| !finding.rule_id.starts_with("nodejs.runtime."))
    );
}

#[test]
fn npm_dev_engines_and_mise_report_and_classify() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-dev-engines",
        &[
            (
                "package.json",
                "{\n  \"overrides\": { \"devEngines\": { \"runtime\": \"decoy\" } },\n  \"devEngines\": {\n    \"runtime\": [null, { \"name\": \"node\", \"version\": \"18.x\" }, { \"name\": \"node\", \"version\": \"lts\" }],\n    \"packageManager\": { \"name\": \"bun\", \"version\": \"1.0.29\" }\n  }\n}\n",
            ),
            (
                ".mise.toml",
                "[tools]\ndeno = \"1.46.3\"\npython = \"latest\"\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let mut findings: Vec<(String, f64)> = analysis
        .findings
        .iter()
        .map(|finding| {
            (
                finding.rule_id.clone(),
                finding.location.line.unwrap_or(0.0),
            )
        })
        .collect();
    findings.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.total_cmp(&right.1))
    });
    assert_eq!(
        findings,
        vec![
            ("deno.bun.runtime.eol-1.0".to_owned(), 5.0),
            ("nodejs.runtime.eol-18".to_owned(), 4.0),
        ]
    );
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|reference| (reference.reference.as_str(), reference.location.line))
            .collect::<Vec<_>>(),
        vec![("lts", Some(4.0))]
    );

    let fixture = TempRepo::fixture(
        "npm-dev-engines-file",
        "tests/fixtures/version-files/dev-engines",
    );
    let manifest = std::fs::read_to_string(format!("{}/package.json", fixture.path())).unwrap();
    let entries = npm::dev_engines::dev_engine_entries(&manifest, "runtime").unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "node");
    assert_eq!(entries[0].version, "26.13.1");
    assert_eq!(entries[0].line, 10.0);
    let managers = npm::dev_engines::dev_engine_entries(&manifest, "packageManager").unwrap();
    assert_eq!(managers.len(), 1);
    assert_eq!(managers[0].name, "pnpm");
    assert_eq!(managers[0].line, 5.0);
}

#[test]
fn npm_workspace_malformed_manifest_and_root_error() {
    let rules = npm_rules();
    for hostile in ["null", "[]", "42", "\"text\""] {
        let repo = TempRepo::with_files(
            "npm-hostile-workspace",
            &[
                (
                    "package.json",
                    "{\"private\":true,\"workspaces\":[\"packages/*\"]}\n",
                ),
                ("packages/bad/package.json", hostile),
                (
                    "packages/good/package.json",
                    "{\"engines\":{\"node\":\">=14\"}}\n",
                ),
            ],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert!(
            analysis
                .findings
                .iter()
                .any(|finding| finding.location.path == "packages/good/package.json"),
            "{hostile}"
        );
    }
    let repo = TempRepo::with_files("npm-root-hostile", &[("package.json", "null")]);
    let masking = TestMasking::identity();
    let error =
        npm::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary(), &masking)
            .unwrap_err();
    assert!(
        error
            .message
            .contains("package.json must contain a JSON object"),
        "{}",
        error.message
    );
}

#[test]
fn npm_bun_lock_fixture_comments_and_lockb_diagnostic() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-bun-lock",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            (
                "bun.lock",
                "// Bun lockfile v1\n{\n  /* metadata block */\n  \"lockfileVersion\": 1,\n  \"workspaces\": {\"\": {\"dependencies\": {\"request\": \"^2.88.0\"}}},\n  \"packages\": {\n    \"request\": [\"request@2.88.2\", \"\", {\"dependencies\": {}}, \"sha512-comment-test-hash\"],\n  },\n}\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(
        analysis.findings[0].rule_id,
        "npm.package.request.deprecated"
    );
    assert!(summary_of(&analysis.findings[0]).contains("resolved: 2.88.2"));
    assert_eq!(
        analysis.findings[0].confidence,
        Some(offing::types::Confidence::InferredFromLock)
    );

    let repo = TempRepo::with_files(
        "npm-bun-lockb",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            ("bun.lockb", "\u{0}bun-lockb-binary-data\u{1}\u{2}\u{3}"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.unclassified.len(), 1);
    let item = &analysis.unclassified[0];
    assert_eq!(item.component, "bun.lockb");
    assert_eq!(item.reference, "bun.lockb");
    assert_eq!(item.location.path, "bun.lockb");
    assert_eq!(item.location.line, Some(1.0));
    assert!(item.reason.to_lowercase().contains("binary"));
    assert!(item.reason.contains("bun install"));
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(
        analysis.findings[0].confidence,
        Some(offing::types::Confidence::Range)
    );

    let workspace = TempRepo::with_files(
        "npm-bun-lockb-workspace",
        &[
            ("package.json", "{\"workspaces\":[\"packages/*\"]}\n"),
            (
                "packages/app/package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            ("packages/app/bun.lockb", "\u{0}bun-lockb\u{1}"),
        ],
    );
    let analysis = analyze(workspace.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .unclassified
            .iter()
            .any(|reference| reference.location.path == "packages/app/bun.lockb")
    );

    let malformed = TempRepo::with_files(
        "npm-bun-malformed",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            ("bun.lock", "not valid json {"),
        ],
    );
    let analysis = analyze(malformed.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(
        analysis.findings[0].confidence,
        Some(offing::types::Confidence::Range)
    );
    assert!(summary_of(&analysis.findings[0]).contains("not found in a supported lockfile"));
}

#[test]
fn npm_transitive_paths_from_lockfiles() {
    let rules = npm_rules();
    let manifest = "{\"dependencies\":{\"web-kit\":\"^1.0.0\"}}\n";
    let lock = "{\n  \"lockfileVersion\": 3,\n  \"packages\": {\n    \"\": {\"dependencies\": {\"web-kit\": \"^1.0.0\"}},\n    \"node_modules/web-kit\": {\"version\": \"1.0.0\", \"dependencies\": {\"http-layer\": \"^2.0.0\", \"other-layer\": \"^1.0.0\"}},\n    \"node_modules/http-layer\": {\"version\": \"2.0.0\", \"dependencies\": {\"request\": \"^2.88.0\"}},\n    \"node_modules/other-layer\": {\"version\": \"1.0.0\", \"dependencies\": {\"http-layer\": \"^2.0.0\"}},\n    \"node_modules/request\": {\"version\": \"2.88.2\"}\n  }\n}\n";
    let repo = TempRepo::with_files(
        "npm-transitive",
        &[("package.json", manifest), ("package-lock.json", lock)],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let findings: Vec<&offing::types::DetectorFinding> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id.contains("request"))
        .collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].dependency_path,
        Some(vec![
            "web-kit".into(),
            "http-layer".into(),
            "request".into()
        ])
    );
    assert!(
        findings[0]
            .summary
            .contains("not declared directly; web-kit")
    );

    let pnpm = "lockfileVersion: '9.0'\nsnapshots:\n  web-kit@1.0.0:\n    dependencies:\n      http-layer: 2.0.0\n  http-layer@2.0.0:\n    dependencies:\n      request: 2.88.2\n  request@2.88.2: {}\n";
    let repo = TempRepo::with_files(
        "npm-transitive-pnpm",
        &[("package.json", manifest), ("pnpm-lock.yaml", pnpm)],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let finding = analysis
        .findings
        .iter()
        .find(|f| f.rule_id.contains("request"))
        .unwrap();
    assert_eq!(
        finding.dependency_path,
        Some(vec![
            "web-kit".into(),
            "http-layer".into(),
            "request".into()
        ])
    );

    let yarn = "\"web-kit@^1.0.0\":\n  version \"1.0.0\"\n  dependencies:\n    http-layer \"^2.0.0\"\n\n\"http-layer@^2.0.0\":\n  version \"2.0.0\"\n  dependencies:\n    request \"^2.88.0\"\n\n\"request@^2.88.0\":\n  version \"2.88.2\"\n";
    let repo = TempRepo::with_files(
        "npm-transitive-yarn",
        &[("package.json", manifest), ("yarn.lock", yarn)],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let finding = analysis
        .findings
        .iter()
        .find(|f| f.rule_id.contains("request"))
        .unwrap();
    assert_eq!(
        finding.dependency_path,
        Some(vec![
            "web-kit".into(),
            "http-layer".into(),
            "request".into()
        ])
    );

    let unreachable = "{\"lockfileVersion\":3,\"packages\":{\"node_modules/web-kit\":{\"version\":\"1.0.0\"},\"node_modules/request\":{\"version\":\"2.88.2\"}}}\n";
    let repo = TempRepo::with_files(
        "npm-transitive-unreachable",
        &[
            ("package.json", manifest),
            ("package-lock.json", unreachable),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| !finding.rule_id.contains("request"))
    );

    let bun = "{\n  \"packages\": {\n    \"web-kit\": [\"web-kit@1.0.0(peer@1.0.0)\", \"\", {\"dependencies\":{\"http-layer\":\"^2.0.0\"}}, \"sha512-a\"],\n    \"http-layer\": [\"alias@npm:http-layer@2.0.0\", \"\", {\"dependencies\":{\"request\":\"^2.88.0\"}}, \"sha512-b\"],\n    \"request@2.88.2\": [7, \"\"],\n    \"unparsable\": [\"unparsable\", \"\"],\n    \"empty\": [],\n    \"not-an-array\": \"request@2.88.2\"\n  }\n}\n";
    let repo = TempRepo::with_files(
        "npm-transitive-bun",
        &[("package.json", manifest), ("bun.lock", bun)],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let finding = analysis
        .findings
        .iter()
        .find(|f| f.rule_id.contains("request"))
        .unwrap();
    assert_eq!(
        finding.dependency_path,
        Some(vec![
            "web-kit".into(),
            "http-layer".into(),
            "request".into()
        ])
    );

    for contents in [
        "{ not json",
        "null",
        "42",
        "{}",
        "{\"packages\":1}",
        "{\"packages\":{\"request\":[\"request@2.88.2\"]}}",
    ] {
        let repo = TempRepo::with_files(
            "npm-bun-invalid",
            &[
                (
                    "package.json",
                    "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
                ),
                ("bun.lock", contents),
            ],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert!(
            analysis
                .findings
                .iter()
                .any(|finding| finding.rule_id.contains("request")),
            "{contents}"
        );
    }
}

#[test]
fn npm_non_string_dependency_ranges_preserve_summary_and_skip_version_limited_rules() {
    use offing::port::detectors::npm::rules::{match_package_rules, matched_rule_finding};
    use std::collections::{HashMap, HashSet};

    let project = |range: serde_json::Value| npm::project::NpmProject {
        directory: String::new(),
        manifest_path: "/repo/package.json".to_owned(),
        contents: "{\n  \"dependencies\": {\n    \"pkg\": null\n  }\n}\n".to_owned(),
        manifest: json!({"dependencies": {"pkg": range}}),
        resolved: Default::default(),
        graph: Default::default(),
    };
    let rule = |vers: Option<&str>| {
        let mut rule = json!({
            "id": "npm.test.range",
            "package": "pkg",
            "purl": "pkg:npm/pkg",
            "event": "deprecated",
            "title": "T",
            "summary": "S",
            "severity": "medium",
            "sources": []
        });
        if let Some(vers) = vers {
            rule["vers"] = json!(vers);
        }
        rule
    };
    let usage = HashMap::from([("npm.test.range".to_owned(), Vec::new())]);

    for (range, text) in [
        (json!(null), "null"),
        (json!(123), "123"),
        (json!(true), "true"),
        (json!({"a": 1}), "[object Object]"),
        (json!(["1", "2"]), "1,2"),
    ] {
        let project = project(range);
        let matched = match_package_rules(&project, &[rule(None)]).unwrap();
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].range, text);
        let finding =
            matched_rule_finding("/repo", &matched[0], &usage, &[], &HashSet::new()).unwrap();
        assert!(
            finding.summary.starts_with(&format!(
                "pkg is declared in dependencies as {text}; resolved:"
            )),
            "{}",
            finding.summary
        );
        assert_eq!(finding.confidence, Some(offing::types::Confidence::Range));
    }

    let null_range = project(json!(null));
    assert!(
        match_package_rules(&null_range, &[rule(Some("vers:npm/1.0.0"))])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn npm_non_string_node_engines_match_the_oracle_error_and_falsy_values() {
    let rules = npm_rules();
    for field in ["engines", "volta"] {
        let numeric = TempRepo::with_files(
            "npm-node-number",
            &[(
                "package.json",
                &format!("{{\"{field}\":{{\"node\":18}}}}\n"),
            )],
        );
        let error = npm::index::analyze_with_rules(
            &context(numeric.path()),
            &rules,
            &empty_boundary(),
            &TestMasking::identity(),
        )
        .unwrap_err();
        assert_eq!(error.name, "TypeError");
        assert_eq!(error.message, "value.trim is not a function");

        let falsy = TempRepo::with_files(
            "npm-node-false",
            &[(
                "package.json",
                &format!("{{\"{field}\":{{\"node\":false}}}}\n"),
            )],
        );
        assert!(
            analyze(falsy.path(), &rules, &empty_boundary())
                .findings
                .is_empty()
        );

        let string = TempRepo::with_files(
            "npm-node-string",
            &[(
                "package.json",
                &format!("{{\"{field}\":{{\"node\":\"18\"}}}}\n"),
            )],
        );
        let analysis = analyze(string.path(), &rules, &empty_boundary());
        assert_eq!(analysis.findings.len(), 1);
        assert_eq!(analysis.findings[0].rule_id, "nodejs.runtime.eol-18");
    }
}

#[test]
fn npm_usage_attachment_skips_and_unmeasured_mentions() {
    let rules = npm_rules();
    let repo = TempRepo::with_files(
        "npm-usage",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/request\":{\"version\":\"2.88.2\"}}}\n",
            ),
            ("src/client.ts", "import request from \"request\";\n"),
        ],
    );
    let boundary = TestBoundary::new()
        .with_usages(&[(
            "npm.package.request.deprecated",
            vec![
                usage_json("src/client.ts", 1.0, "typescript", "import", "request"),
                usage_json("src/client.ts", 2.0, "typescript", "call", "request.get"),
            ],
        )])
        .with_skips(&["src/broken.ts: cannot read file"]);
    let analysis = analyze(repo.path(), &rules, &boundary);
    let request = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.request.deprecated")
        .unwrap();
    assert_eq!(request.usages.as_ref().map(Vec::len), Some(2));
    assert_eq!(
        request.impact.as_ref().map(|impact| impact.usage_count),
        Some(2.0)
    );
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "source-usage");
    assert_eq!(analysis.unclassified[0].reference, "src/broken.ts");
    assert_eq!(analysis.unclassified[0].reason, "cannot read file");

    let mentioned = TempRepo::with_files(
        "npm-mentioned",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/request\":{\"version\":\"2.88.2\"}}}\n",
            ),
            ("mention.ts", "const label = \"request\";\n"),
        ],
    );
    let analysis = analyze(mentioned.path(), &rules, &empty_boundary());
    let request = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.request.deprecated")
        .unwrap();
    assert_eq!(request.usages, None);
    assert_eq!(request.impact, None);

    let shared = TempRepo::with_files(
        "npm-shared-mention",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"request\":\"^2.88.0\"}}\n",
            ),
            (
                "package-lock.json",
                "{\"lockfileVersion\":3,\"packages\":{\"node_modules/request\":{\"version\":\"2.88.2\"}}}\n",
            ),
            (".eslintrc", "{\"plugins\":[\"request\"]}\n"),
        ],
    );
    let analysis = analyze(shared.path(), &rules, &empty_boundary());
    let request = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.request.deprecated")
        .unwrap();
    assert_eq!(request.usages, None);
    assert_eq!(request.impact, None);
    let _ = triple(&analysis.findings[0]);
}

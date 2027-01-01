mod package_common;

use offing::port::detectors::{deno, go, rust};
use offing::types::DetectorInputs;
use package_common::{
    TempRepo, TestBoundary, analysis_triplets, assert_detector_conformance,
    assert_deterministic_analysis, context, empty_boundary, registry_rules, summary_of, triple,
    usage_json,
};
use serde_json::json;

fn wildcard_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pattern_index, mut text_index) = (0, 0);
    let mut star = None;
    let mut retry = 0;
    while text_index < text.len() {
        if pattern_index < pattern.len() && pattern[pattern_index] == text[text_index] {
            pattern_index += 1;
            text_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == '*' {
            star = Some(pattern_index);
            pattern_index += 1;
            retry = text_index;
        } else if let Some(position) = star {
            pattern_index = position + 1;
            retry += 1;
            text_index = retry;
        } else {
            return false;
        }
    }
    while pattern_index < pattern.len() && pattern[pattern_index] == '*' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
}

fn declares_input(inputs: &DetectorInputs, path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    let normalized = normalized.strip_prefix("./").unwrap_or(&normalized);
    let base = normalized
        .rsplit('/')
        .next()
        .unwrap_or(normalized)
        .to_lowercase();
    if inputs
        .file_names
        .iter()
        .flatten()
        .any(|pattern| wildcard_matches(pattern, &base))
    {
        return true;
    }
    if inputs
        .extensions
        .iter()
        .chain(inputs.source_extensions.iter())
        .flatten()
        .any(|extension| base.ends_with(&extension.to_lowercase()))
    {
        return true;
    }
    inputs.directories.iter().flatten().any(|directory| {
        let prefix = format!("{}/", directory.trim_end_matches('/'));
        normalized.starts_with(&prefix) || normalized.contains(&format!("/{prefix}"))
    })
}

fn check_declared_inputs(inputs: &DetectorInputs, reads: &[String]) -> Result<(), String> {
    let mut paths = reads.to_vec();
    paths.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    paths.dedup();
    let undeclared: Vec<String> = paths
        .into_iter()
        .filter(|path| !declares_input(inputs, path))
        .collect();
    if undeclared.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "read {}, which its inputs do not declare",
            undeclared
                .iter()
                .map(|path| format!("\"{path}\""))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

#[test]
fn deno_fixtures_declare_every_opened_input() {
    let rules = registry_rules("deno");
    let inputs: DetectorInputs =
        serde_json::from_value(deno::index::deno_detector_inputs()).unwrap();
    for (fixture, expected_reads) in [
        ("zero", vec![".bun-version", ".tool-versions", "deno.json"]),
        (
            "negative",
            vec![".bun-version", ".tool-versions", "bunfig.toml", "deno.json"],
        ),
    ] {
        let repo = TempRepo::fixture(
            &format!("deno-inputs-{fixture}"),
            &format!("tests/fixtures/deno/{fixture}"),
        );
        repo.write(&[("README.md", "not a deno or bun declaration\n")]);
        assert!(
            std::path::Path::new(repo.path())
                .join("README.md")
                .is_file(),
            "the negative control needs an undeclared, finding-free fixture file"
        );
        let mut reads = Vec::new();
        let analysis =
            deno::index::analyze_with_rules_observed(&context(repo.path()), &rules, &mut |path| {
                reads.push(path.to_owned())
            })
            .unwrap();
        assert!(analysis.findings.is_empty(), "{fixture}");
        assert!(analysis.unclassified.is_empty(), "{fixture}");
        let mut sorted = reads.clone();
        sorted.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
        sorted.dedup();
        assert_eq!(
            sorted,
            expected_reads
                .iter()
                .map(|path| (*path).to_owned())
                .collect::<Vec<_>>(),
            "{fixture} reads"
        );
        check_declared_inputs(&inputs, &reads).unwrap();

        let mut rejected = reads.clone();
        rejected.push("README.md".to_owned());
        let error = check_declared_inputs(&inputs, &rejected).unwrap_err();
        assert_eq!(error, "read \"README.md\", which its inputs do not declare");
    }
}

#[test]
fn deno_detector_reports_fixture_pins() {
    let rules = registry_rules("deno");
    let repo = TempRepo::fixture("deno-1", "tests/fixtures/deno/deno-1");
    let analysis = deno::index::analyze_with_rules(&context(repo.path()), &rules).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "deno.runtime.eol-1.x".to_owned(),
            "deno.json".to_owned(),
            2.0
        )]
    );

    let repo = TempRepo::fixture("deno-tools", "tests/fixtures/deno/tool-versions");
    let analysis = deno::index::analyze_with_rules(&context(repo.path()), &rules).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "deno.runtime.eol-1.x".to_owned(),
                ".tool-versions".to_owned(),
                3.0
            ),
            (
                "deno.bun.runtime.eol-0.x".to_owned(),
                ".tool-versions".to_owned(),
                4.0
            ),
            (
                "deno.bun.runtime.eol-1.0".to_owned(),
                ".tool-versions".to_owned(),
                4.0
            ),
        ]
    );

    let repo = TempRepo::fixture("deno-bun", "tests/fixtures/deno/bun-1");
    let analysis = deno::index::analyze_with_rules(&context(repo.path()), &rules).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "deno.bun.runtime.eol-1.0".to_owned(),
                ".bun-version".to_owned(),
                1.0
            ),
            (
                "deno.bun.runtime.eol-0.x".to_owned(),
                "bunfig.toml".to_owned(),
                1.0
            ),
        ]
    );
}

#[test]
fn deno_detector_is_quiet_on_negative_zero_and_malformed_fixtures() {
    let rules = registry_rules("deno");
    for directory in ["negative", "zero", "malformed"] {
        let repo = TempRepo::fixture("deno-clean", &format!("tests/fixtures/deno/{directory}"));
        let analysis = deno::index::analyze_with_rules(&context(repo.path()), &rules).unwrap();
        assert!(analysis.findings.is_empty(), "{directory}");
    }
}

#[test]
fn rust_detector_reports_positive_fixture_findings() {
    let rules = registry_rules("rust");
    let repo = TempRepo::fixture("rust-positive", "tests/fixtures/rust/positive");
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "rust.crate.failure.unmaintained".to_owned(),
                "Cargo.toml".to_owned(),
                8.0
            ),
            (
                "rust.crate.tempdir.unmaintained".to_owned(),
                "Cargo.toml".to_owned(),
                9.0
            ),
            (
                "rust.crate.atty.unmaintained".to_owned(),
                "Cargo.toml".to_owned(),
                11.0
            ),
            (
                "rust.crate.ansi-term.unmaintained".to_owned(),
                "Cargo.toml".to_owned(),
                14.0
            ),
            (
                "rust.toolchain.end-of-support-1.98-and-older".to_owned(),
                "legacy/rust-toolchain".to_owned(),
                1.0,
            ),
            (
                "rust.toolchain.end-of-support-1.98-and-older".to_owned(),
                "rust-toolchain.toml".to_owned(),
                2.0,
            ),
            (
                "rust.crate.failure.unmaintained".to_owned(),
                "workspace/Cargo.toml".to_owned(),
                8.0,
            ),
        ]
    );
    let failure = &analysis.findings[0];
    assert!(summary_of(failure).contains("failure 0.1.8"));
    assert_eq!(failure.usages.as_ref().map(Vec::len), Some(0));
    assert_eq!(analysis.findings[4].usages, None);
}

#[test]
fn deno_rust_and_go_fixtures_satisfy_detector_conformance() {
    let deno_rules = registry_rules("deno");
    for (label, path) in [
        ("deno-1", "tests/fixtures/deno/deno-1"),
        ("tools", "tests/fixtures/deno/tool-versions"),
        ("bun", "tests/fixtures/deno/bun-1"),
        ("positive", "tests/fixtures/deno/positive"),
        ("negative", "tests/fixtures/deno/negative"),
        ("zero", "tests/fixtures/deno/zero"),
        ("malformed", "tests/fixtures/deno/malformed"),
    ] {
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        if !source.is_dir() {
            continue;
        }
        let repo = TempRepo::fixture(&format!("deno-conformance-{label}"), path);
        let first = deno::index::analyze_with_rules(&context(repo.path()), &deno_rules).unwrap();
        let second = deno::index::analyze_with_rules(&context(repo.path()), &deno_rules).unwrap();
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }

    let rust_rules = registry_rules("rust");
    for (label, path) in [
        ("positive", "tests/fixtures/rust/positive"),
        ("negative", "tests/fixtures/rust/negative"),
        ("zero", "tests/fixtures/rust/zero"),
        ("malformed", "tests/fixtures/rust/malformed"),
    ] {
        let repo = TempRepo::fixture(&format!("rust-conformance-{label}"), path);
        let first =
            rust::index::analyze_with_rules(&context(repo.path()), &rust_rules, &empty_boundary())
                .unwrap();
        let second =
            rust::index::analyze_with_rules(&context(repo.path()), &rust_rules, &empty_boundary())
                .unwrap();
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }

    let go_rules = registry_rules("go");
    for (label, path) in [
        ("positive", "tests/fixtures/go/positive"),
        ("negative", "tests/fixtures/go/negative"),
        ("zero", "tests/fixtures/go/zero"),
        ("malformed", "tests/fixtures/go/malformed"),
    ] {
        let repo = TempRepo::fixture(&format!("go-conformance-{label}"), path);
        let first =
            go::index::analyze_with_rules(&context(repo.path()), &go_rules, &empty_boundary())
                .unwrap();
        let second =
            go::index::analyze_with_rules(&context(repo.path()), &go_rules, &empty_boundary())
                .unwrap();
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }
}

#[test]
fn rust_detector_is_quiet_on_negative_zero_and_malformed_fixtures() {
    let rules = registry_rules("rust");
    for directory in ["negative", "zero", "malformed"] {
        let repo = TempRepo::fixture("rust-clean", &format!("tests/fixtures/rust/{directory}"));
        let analysis =
            rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary())
                .unwrap();
        assert!(analysis.findings.is_empty(), "{directory}");
        assert!(analysis.unclassified.is_empty(), "{directory}");
    }
}

#[test]
fn rust_channels_and_release_lines_follow_the_fixture_rules() {
    let rules = registry_rules("rust");
    let repo = TempRepo::with_files(
        "rust-channels",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"a\"\nedition = \"2015\"\nrust-version = \"1.30\"\n",
            ),
            (
                "rust-toolchain.toml",
                "[toolchain]\nchannel = \"nightly-2022-01-01\"\n",
            ),
            (
                "stable/rust-toolchain.toml",
                "[toolchain]\nchannel = \"stable\"\n",
            ),
            ("beta/rust-toolchain", "beta\n"),
        ],
    );
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty());
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|item| (item.location.path.as_str(), item.reference.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("beta/rust-toolchain", "beta"),
            ("rust-toolchain.toml", "nightly-2022-01-01"),
        ]
    );

    let repo = TempRepo::with_files(
        "rust-releases",
        &[
            ("a/rust-toolchain", "1.100.1\n"),
            ("b/rust-toolchain", "1.101\n"),
            ("c/rust-toolchain", "1.98\n"),
        ],
    );
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(analysis.findings[0].location.path, "c/rust-toolchain");
}

#[test]
fn rust_yanked_crates_are_reported_only_for_direct_declarations() {
    let yanked_rule = json!({
        "id": "rust.crate.bytes.yanked",
        "ecosystem": "rust",
        "purl": "pkg:cargo/bytes",
        "vers": "vers:cargo/0.5.0|0.5.1|1.6.0",
        "event": "removed",
        "title": "4 versions of bytes are yanked",
        "summary": "crates.io lists these versions of bytes as yanked.",
        "severity": "medium",
        "replacement": "A version of bytes that is not yanked",
        "sources": [{"title": "bytes on crates.io", "url": "https://crates.io/crates/bytes/versions"}]
    });
    let lock_entry = |name: &str, version: &str| {
        format!(
            "[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
        )
    };
    let lock = format!(
        "version = 3\n\n{}{}",
        lock_entry("bytes", "1.6.0"),
        lock_entry("memchr", "2.3.1")
    );
    let repo = TempRepo::with_files(
        "rust-yanked",
        &[
            ("Cargo.toml", "[workspace]\nmembers = [\"app\"]\n"),
            (
                "app/Cargo.toml",
                "[package]\nname = \"app\"\n\n[dependencies]\nbytes = \"1\"\n",
            ),
            ("Cargo.lock", &lock),
        ],
    );
    let analysis = rust::index::analyze_with_rules(
        &context(repo.path()),
        std::slice::from_ref(&yanked_rule),
        &empty_boundary(),
    )
    .unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "rust.crate.bytes.yanked".to_owned(),
            "Cargo.lock".to_owned(),
            5.0
        )]
    );
    assert!(summary_of(&analysis.findings[0]).contains("resolves bytes 1.6.0, which is yanked"));

    let not_yanked = format!("version = 3\n\n{}", lock_entry("bytes", "1.7.0"));
    let repo = TempRepo::with_files(
        "rust-not-yanked",
        &[
            ("Cargo.toml", "[dependencies]\nbytes = \"1\"\n"),
            ("Cargo.lock", &not_yanked),
        ],
    );
    let analysis = rust::index::analyze_with_rules(
        &context(repo.path()),
        std::slice::from_ref(&yanked_rule),
        &empty_boundary(),
    )
    .unwrap();
    assert!(analysis.findings.is_empty());

    let repo = TempRepo::with_files(
        "rust-transitive-yanked",
        &[
            ("Cargo.toml", "[dependencies]\nserde = \"1\"\n"),
            ("Cargo.lock", &lock),
        ],
    );
    let analysis = rust::index::analyze_with_rules(
        &context(repo.path()),
        std::slice::from_ref(&yanked_rule),
        &empty_boundary(),
    )
    .unwrap();
    assert!(analysis.findings.is_empty());
}

#[test]
fn rust_path_git_workspace_and_dynamic_dependencies_are_ignored() {
    let rules = registry_rules("rust");
    let repo = TempRepo::with_files(
        "rust-dynamic",
        &[(
            "Cargo.toml",
            "[dependencies]\nfailure = { path = \"../failure\" }\ntempdir = { git = \"https://example.com/tempdir\" }\natty = { workspace = true }\nansi_term = \"${V}\"\nconsole = { package = \"atty\", version = \"0.2\" }\n",
        )],
    );
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "rust.crate.atty.unmaintained".to_owned(),
            "Cargo.toml".to_owned(),
            6.0
        )]
    );
}

#[test]
fn rust_nested_crates_and_skipped_directories() {
    let rules = registry_rules("rust");
    let repo = TempRepo::with_files(
        "rust-nested",
        &[
            ("crates/a/Cargo.toml", "[dependencies]\nfailure = \"0.1\"\n"),
            (
                "target/debug/Cargo.toml",
                "[dependencies]\nfailure = \"0.1\"\n",
            ),
            ("vendor/x/Cargo.toml", "[dependencies]\nfailure = \"0.1\"\n"),
            (
                "tests/fixtures/old/Cargo.toml",
                "[dependencies]\nfailure = \"0.1\"\n",
            ),
        ],
    );
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(
        std::path::Path::new(repo.path()).join("crates"),
        std::path::Path::new(repo.path()).join("linked"),
    );
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(analysis.findings[0].location.path, "crates/a/Cargo.toml");
    assert_eq!(analysis.findings.len(), 1);

    let repo = TempRepo::with_files("rust-empty", &[("README.md", "x\n")]);
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty());
    assert!(analysis.unclassified.is_empty());
}

#[test]
fn rust_abandoned_rules_attach_injected_usages() {
    let rules = registry_rules("rust");
    let repo = TempRepo::with_files(
        "rust-usage",
        &[
            ("Cargo.toml", "[dependencies]\nfailure = \"0.1\"\n"),
            ("src/lib.rs", "use failure::Error;\n"),
        ],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "rust.crate.failure.unmaintained:Cargo.toml:2",
        vec![usage_json("src/lib.rs", 1.0, "rust", "import", "failure")],
    )]);
    let analysis =
        rust::index::analyze_with_rules(&context(repo.path()), &rules, &boundary).unwrap();
    let finding = &analysis.findings[0];
    assert_eq!(finding.rule_id, "rust.crate.failure.unmaintained");
    assert_eq!(finding.usages.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        finding.impact.as_ref().map(|impact| impact.usage_count),
        Some(1.0)
    );
}

#[test]
fn go_detector_reports_positive_fixture_findings() {
    let rules = registry_rules("go");
    let repo = TempRepo::fixture("go-positive", "tests/fixtures/go/positive");
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "go.runtime.end-of-support-1.22".to_owned(),
                "go.mod".to_owned(),
                3.0
            ),
            (
                "go.runtime.end-of-support-1.23".to_owned(),
                "go.mod".to_owned(),
                5.0
            ),
            (
                "go.runtime.end-of-support-1.22".to_owned(),
                "go.work".to_owned(),
                1.0
            ),
            (
                "go.runtime.end-of-support-1.23".to_owned(),
                "go.work".to_owned(),
                3.0
            ),
        ]
    );
    assert_eq!(
        analysis.findings[0].severity,
        offing::types::Severity::Medium
    );
    assert!(summary_of(&analysis.findings[0]).contains("go directive 1.22.4 is on Go 1.22"));
    assert!(summary_of(&analysis.findings[1]).contains("toolchain go1.23.1 is on Go 1.23"));
}

#[test]
fn go_detector_is_quiet_on_negative_zero_and_malformed_fixtures() {
    let rules = registry_rules("go");
    for directory in ["negative", "zero", "malformed"] {
        let repo = TempRepo::fixture("go-clean", &format!("tests/fixtures/go/{directory}"));
        let analysis =
            go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary())
                .unwrap();
        assert!(analysis.findings.is_empty(), "{directory}");
        assert!(analysis.unclassified.is_empty(), "{directory}");
    }
}

#[test]
fn go_supported_versions_nested_modules_and_unclassified_toolchains() {
    let rules = registry_rules("go");
    let repo = TempRepo::with_files(
        "go-nested",
        &[
            ("go.mod", "module a\n\ngo 1.26\n"),
            ("services/api/go.mod", "module b\n\ngo 1.22.0\n"),
            ("vendor/x/go.mod", "module c\n\ngo 1.21\n"),
            ("tests/fixtures/old/go.mod", "module d\n\ngo 1.21\n"),
        ],
    );
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "go.runtime.end-of-support-1.22".to_owned(),
            "services/api/go.mod".to_owned(),
            3.0
        )]
    );

    let repo = TempRepo::with_files(
        "go-versions",
        &[("go.mod", "module a\n\ngo 1.22\ntoolchain go1.23rc1\n")],
    );
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.location.line)
            .collect::<Vec<_>>(),
        vec![Some(3.0), Some(4.0)]
    );
    assert!(analysis.unclassified.is_empty());

    let repo = TempRepo::with_files("go-empty", &[("README.md", "x\n")]);
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty());
    assert!(analysis.unclassified.is_empty());
}

#[test]
fn go_module_rules_match_purl_and_skip_incompatible_suffix() {
    let rule = json!({
        "id": "go.module.example.deprecated",
        "purl": "pkg:golang/example.com/old",
        "vers": "vers:golang/<2.0.0",
        "event": "deprecated",
        "sources": []
    });
    let rules = vec![rule.clone()];
    assert_eq!(
        go::index::match_module(&rules, "example.com/old", "v1.9.0").unwrap(),
        Some(rule.clone())
    );
    assert_eq!(
        go::index::match_module(&rules, "example.com/old", "v1.9.0+incompatible").unwrap(),
        Some(rule)
    );
    assert_eq!(
        go::index::match_module(&rules, "example.com/old", "v2.0.0").unwrap(),
        None
    );
    assert_eq!(
        go::index::match_module(&rules, "example.com/other", "v1.0.0").unwrap(),
        None
    );
    assert_eq!(
        go::index::match_module(&rules, "example.com/old", "not-a-version").unwrap(),
        None
    );
}

#[test]
fn go_old_directives_and_usage_attachment() {
    let rules = registry_rules("go");
    let repo = TempRepo::with_files(
        "go-old",
        &[
            ("go.mod", "module a\n\ngo 1.15\n"),
            (
                "tools/go.mod",
                "module b\n\ngo 1.20.3\ntoolchain go1.20.14\n",
            ),
            ("ok/go.mod", "module c\n\ngo 1.26\n"),
        ],
    );
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis.findings.iter().map(triple).collect::<Vec<_>>(),
        vec![
            (
                "go.runtime.end-of-support-1.20-and-older".to_owned(),
                "go.mod".to_owned(),
                3.0
            ),
            (
                "go.runtime.end-of-support-1.20-and-older".to_owned(),
                "tools/go.mod".to_owned(),
                3.0
            ),
            (
                "go.runtime.end-of-support-1.20-and-older".to_owned(),
                "tools/go.mod".to_owned(),
                4.0
            ),
        ]
    );
    assert_eq!(analysis.findings[2].severity, offing::types::Severity::High);

    let module_rule = json!({
        "id": "go.module.example.deprecated",
        "purl": "pkg:golang/example.com/old",
        "vers": "vers:golang/<2.0.0",
        "event": "deprecated",
        "title": "old is deprecated",
        "summary": "Use new.",
        "severity": "high",
        "sources": [],
        "usage": [{"kind": "import", "language": "go", "module": "example.com/old"}]
    });
    let repo = TempRepo::with_files(
        "go-usage",
        &[
            ("go.mod", "module a\n\nrequire example.com/old v1.2.3\n"),
            ("main.go", "package main\nimport _ \"example.com/old\"\n"),
        ],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "go.module.example.deprecated:go.mod:3",
        vec![usage_json(
            "main.go",
            2.0,
            "go",
            "import",
            "example.com/old",
        )],
    )]);
    let analysis =
        go::index::analyze_with_rules(&context(repo.path()), &[module_rule], &boundary).unwrap();
    let finding = &analysis.findings[0];
    assert_eq!(finding.usages.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        finding.impact.as_ref().map(|impact| impact.affected_files),
        Some(1.0)
    );
}

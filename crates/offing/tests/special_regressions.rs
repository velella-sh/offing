use offing::port::detectors::cpp::parse_cmakelists;
use offing::port::detectors::cpp::parse_conan;
use offing::port::detectors::dart::parse_dart_constraint;
use offing::port::detectors::dart::parse_pubspec;
use offing::port::detectors::dart::parse_pubspec_lock;
use offing::port::detectors::elixir::parse_elixir_runtime;
use offing::port::detectors::elixir::parse_mix_exs;
use offing::port::detectors::elixir::parse_mix_lock;
use offing::port::detectors::game_engines::{parse_godot, parse_unity};
use offing::port::detectors::more_languages::parse as more_parse;
use offing::port::detectors::package_support::impact_for;
use offing::port::detectors::special_support::SpecialUsageBoundary;
use offing::port::detectors::swift::parse_package_resolved;
use offing::port::detectors::swift::parse_package_swift;
use offing::port::detectors::swift::parse_swift_toolchain;
use offing::port::detectors::swift::parse_xcode_project;
use offing::port::detectors::{
    browser_extensions, cpp, dart, elixir, game_engines, more_languages, swift,
};
use offing::port::required::CoreResult;
use offing::port::upgrade::dart_sdk;
use offing::types::{
    DetectorContext, DetectorFinding, SourceUsage, SourceUsageAnalysis, SourceUsageContract,
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempTree {
    path: PathBuf,
}

impl TempTree {
    fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "offing-special-reg-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn root(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    fn write(&self, files: &[(&str, &str)]) {
        for (name, contents) in files {
            let full = self.path.join(name);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(full, contents).unwrap();
        }
    }

    fn fixture(label: &str, relative: &str) -> Self {
        let tree = Self::new(label);
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("tests/fixtures")
            .join(relative);
        copy_tree(&source, &tree.path);
        tree
    }
}

impl Drop for TempTree {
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

fn context(root: &str) -> DetectorContext {
    DetectorContext {
        root: root.to_owned(),
        scanned_at: None,
    }
}

fn triples(findings: &[DetectorFinding]) -> Vec<(String, String, f64)> {
    findings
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

fn rule(overrides: Value) -> Value {
    let mut base = json!({
        "id": "test.rule",
        "ecosystem": "test",
        "purl": "pkg:generic/test",
        "vers": "vers:semver/*",
        "event": "deprecated",
        "title": "Test rule",
        "summary": "Test summary.",
        "severity": "medium",
        "sources": [{"title": "Example", "url": "https://example.com"}],
        "provenance": {"observedAt": "2026-10-20", "reviewedAt": "2026-10-20", "reviewer": "test", "method": "manual"},
    });
    if let (Some(base), Some(overrides)) = (base.as_object_mut(), overrides.as_object()) {
        for (key, value) in overrides {
            base.insert(key.clone(), value.clone());
        }
    }
    base
}

#[test]
fn browser_extension_fixtures_report_exact_lines_and_negative_controls() {
    let mv2 = TempTree::fixture("browser-mv2", "browser-extensions/mv2");
    let findings = browser_extensions::scan(&context(&mv2.root())).unwrap();
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.rule_id.as_str(), finding.location.line))
            .collect::<Vec<_>>(),
        vec![
            ("browser-extension.chrome.manifest-v2", Some(3.0)),
            ("browser-extension.edge-consumer.manifest-v2", Some(3.0)),
        ]
    );
    assert!(findings.iter().all(|finding| {
        finding
            .summary
            .contains("developer.chrome.com/docs/extensions/develop/migrate")
    }));

    let mv3 = TempTree::fixture("browser-mv3", "browser-extensions/mv3-keys");
    let findings = browser_extensions::scan(&context(&mv3.root())).unwrap();
    assert_eq!(
        triples(&findings),
        vec![
            (
                "browser-extension.chrome.manifest-key.browser-action".to_owned(),
                "manifest.json".to_owned(),
                5.0
            ),
            (
                "browser-extension.chrome.manifest-key.page-action".to_owned(),
                "manifest.json".to_owned(),
                6.0
            ),
            (
                "browser-extension.firefox.manifest-key.browser-style".to_owned(),
                "manifest.json".to_owned(),
                8.0
            ),
        ]
    );
    for name in ["zero", "malformed"] {
        let tree = TempTree::fixture(name, &format!("browser-extensions/{name}"));
        assert!(
            browser_extensions::scan(&context(&tree.root()))
                .unwrap()
                .is_empty()
        );
    }

    let parsed = browser_extensions::parse::parse_browser_extensions(
        "{\n\"manifest_version\": 2,\n\"applications\": { \"gecko\": {} },\n\"page_action\": {}\n}",
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        parsed,
        json!({"version": "2", "line": 2, "keys": [{"key": "page_action", "line": 4}], "gecko": true})
    );
    assert!(
        browser_extensions::parse::parse_browser_extensions("{ \"manifest_version\": \"2\" }")
            .unwrap()
            .is_none()
    );
}

#[test]
fn cpp_parsers_and_detector_keep_the_baseline_semantics() {
    let positive = TempTree::fixture("cpp-positive", "cpp/positive");
    let findings = cpp::index::scan(&context(&positive.root())).unwrap();
    assert_eq!(
        triples(&findings),
        vec![(
            "cpp.cmake.policy-below-3.5.removed".to_owned(),
            "CMakeLists.txt".to_owned(),
            1.0
        )]
    );
    for name in ["negative", "zero", "malformed"] {
        let tree = TempTree::fixture(name, &format!("cpp/{name}"));
        assert!(cpp::index::scan(&context(&tree.root())).unwrap().is_empty());
    }
    assert_eq!(
        parse_cmakelists::parse_cmake_lists(
            "cmake_minimum_required(\n  VERSION 3.16\n)\nset(CMAKE_CXX_STANDARD\n  20)\n"
        )
        .unwrap(),
        vec![
            json!({"kind": "cmake-minimum-required", "value": "3.16", "line": 2.0}),
            json!({"kind": "language-standard", "language": "cxx", "value": "20", "line": 5.0}),
        ]
    );
    assert!(
        parse_cmakelists::parse_cmake_lists("cmake_minimum_required(VERSION 3.16))\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_conan::parse_conanfile_txt(
            "[requires]\r\n  zlib/1.2.13@acme/stable#rev1  \r\nopenssl/1.1.1t\r\n"
        )
        .unwrap()
        .len(),
        2
    );
    assert!(
        parse_conan::parse_conanfile_py(
            "class P(ConanFile):\n    requires = \"zlib/1.2.13\" \"openssl/1.1.1t\"\n"
        )
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        parse_conan::parse_conanfile_py(
            "class P(ConanFile):\n    requires = (\"zlib/1.2.13\", \"openssl/1.1.1t\",)\n"
        )
        .unwrap()
        .len(),
        2
    );

    let repo = TempTree::new("cpp-rules");
    repo.write(&[("CMakeLists.txt", "cmake_minimum_required(VERSION 3.4)\n")]);
    let malformed =
        rule(json!({"id": "cpp.malformed", "purl": "pkg:generic/cmake", "vers": "not-a-vers"}));
    let earlier = rule(
        json!({"id": "cpp.earlier", "purl": "pkg:generic/cmake", "vers": "vers:semver/<9.0.0"}),
    );
    let removed = rule(
        json!({"id": "cpp.removed", "purl": "pkg:generic/cmake", "vers": "vers:semver/<3.5.0"}),
    );
    let analysis =
        cpp::index::analyze_with_rules(&context(&repo.root()), &[malformed, earlier, removed])
            .unwrap();
    assert_eq!(analysis.findings[0].rule_id.as_str(), "cpp.earlier");
    let malformed_purl = cpp::index::analyze_with_rules(
        &context(&repo.root()),
        &[rule(json!({"id": "bad", "purl": "not a purl"}))],
    )
    .unwrap();
    assert!(malformed_purl.findings.is_empty());

    assert_eq!(
        parse_cmakelists::parse_cmake_lists("\u{feff}cmake_minimum_required(VERSION 3.4)\n")
            .unwrap(),
        vec![json!({"kind": "cmake-minimum-required", "value": "3.4", "line": 1.0})]
    );
    assert!(
        parse_cmakelists::parse_cmake_lists("\u{0085}cmake_minimum_required(VERSION 3.4)\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_conan::parse_conanfile_py("café = 1; self.requires(\"zlib/1.2.13\")\n").unwrap(),
        vec![json!({"kind": "conan-requirement", "name": "zlib", "value": "1.2.13", "line": 1.0})]
    );
    assert_eq!(
        parse_conan::parse_conanfile_py("\u{feff}self.requires(\"zlib/1.2.13\")\n").unwrap(),
        vec![json!({"kind": "conan-requirement", "name": "zlib", "value": "1.2.13", "line": 1.0})]
    );
}

#[test]
fn cpp_walk_skips_symlinks_vendored_directories_and_depth_past_eight() {
    let deep = (0..9)
        .map(|index| format!("d{index}"))
        .collect::<Vec<_>>()
        .join("/");
    let deep_file = format!("{deep}/CMakeLists.txt");
    let tree = TempTree::new("cpp-walk");
    tree.write(&[
        (
            "src/CMakeLists.txt",
            "cmake_minimum_required(VERSION 3.4)\n",
        ),
        (
            "node_modules/CMakeLists.txt",
            "cmake_minimum_required(VERSION 2.8)\n",
        ),
        (
            "vendor/CMakeLists.txt",
            "cmake_minimum_required(VERSION 2.8)\n",
        ),
        (&deep_file, "cmake_minimum_required(VERSION 3.4)\n"),
    ]);
    let linked = tree.path.join("linked");
    std::fs::create_dir_all(&linked).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        tree.path.join("src/CMakeLists.txt"),
        linked.join("CMakeLists.txt"),
    )
    .unwrap();
    #[cfg(windows)]
    let _ = std::os::windows::fs::symlink_file(
        tree.path.join("src/CMakeLists.txt"),
        linked.join("CMakeLists.txt"),
    );
    let findings = cpp::index::scan(&context(&tree.root())).unwrap();
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.location.path.as_str())
            .collect::<Vec<_>>(),
        vec!["src/CMakeLists.txt"]
    );
}

#[test]
fn dart_ignores_generated_and_vendored_directories() {
    let positive = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/dart/positive/pubspec.yaml.fixture"),
    )
    .unwrap();
    let tree = TempTree::new("dart-ignored");
    tree.write(&[
        (".dart_tool/pubspec.yaml", &positive),
        ("node_modules/x/pubspec.yaml", &positive),
    ]);
    assert!(
        dart::index::scan(&context(&tree.root()))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn dart_sdk_analyzer_reports_unknown_when_pubspec_lock_is_a_directory() {
    let tree = TempTree::new("dart-sdk-dir-lock");
    std::fs::create_dir_all(tree.path.join("pubspec.lock")).unwrap();
    assert!(dart_sdk::dart_sdk_analyzer_applies(&tree.root()).unwrap());
    let issues = dart_sdk::dart_sdk_analyzer_analyze(
        &tree.root(),
        &json!({"runtime": "dart", "version": "3.5"}),
    )
    .unwrap();
    assert_eq!(
        issues,
        vec![json!({
            "analyzer": "dart-sdk",
            "level": "unknown",
            "subject": "Dart SDK",
            "path": "pubspec.lock",
            "reason": "Neither pubspec.lock nor pubspec.yaml records a Dart SDK bound, so 3.5.0 cannot be checked.",
            "evidence": {"kind": "lockfile", "value": "sdks"}
        })]
    );
}

#[test]
fn dart_parsers_and_detector_keep_exact_lines_and_negative_controls() {
    assert_eq!(
        parse_dart_constraint::allowed_dart_lines(">=2.17.0 <3.0.0").unwrap(),
        Some(vec![
            "2.17".to_owned(),
            "2.18".to_owned(),
            "2.19".to_owned()
        ])
    );
    assert_eq!(
        parse_dart_constraint::allowed_dart_lines(">=3.8.0 <4.0.0").unwrap(),
        Some(vec![
            "3.8".to_owned(),
            "3.9".to_owned(),
            "3.10".to_owned(),
            "3.11".to_owned(),
            "3.12".to_owned(),
            "3.13".to_owned()
        ])
    );
    assert_eq!(
        parse_dart_constraint::allowed_dart_lines("^3.11.0").unwrap(),
        Some(vec![
            "3.11".to_owned(),
            "3.12".to_owned(),
            "3.13".to_owned()
        ])
    );
    assert_eq!(
        parse_pubspec::parse_pubspec("environment:\n  sdk: ^3.0.0\n").unwrap(),
        vec![json!({"kind": "dart-sdk", "value": "^3.0.0", "line": 2.0})]
    );
    assert!(
        parse_pubspec::parse_pubspec("dependencies:\n  http: ^1.0.0\n  http: ^1.1.0\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_pubspec_lock::parse_pubspec_lock(
            "packages:\n  http:\n    version: \"1.0.0\"\n    source: hosted\n"
        )
        .unwrap(),
        vec![json!({"kind": "pub-package", "name": "http", "value": "1.0.0", "line": 3.0})]
    );
    assert!(
        parse_pubspec_lock::parse_pubspec_lock(
            "packages:\n  http:\n    source: hosted\n    version: [1.0.0] trailing\n"
        )
        .unwrap()
        .is_empty()
    );

    let positive = TempTree::fixture("dart-positive", "dart/positive");
    let findings = dart::index::scan(&context(&positive.root())).unwrap();
    assert!(
        findings
            .iter()
            .all(|finding| finding.rule_id == "dart.sdk.end-of-support-2-and-older")
    );

    assert_eq!(
        parse_dart_constraint::allowed_dart_lines("\u{feff}>=2.17.0 <3.0.0").unwrap(),
        Some(vec![
            "2.17".to_owned(),
            "2.18".to_owned(),
            "2.19".to_owned()
        ])
    );
    assert_eq!(
        parse_dart_constraint::allowed_dart_lines("\u{0085}>=2.17.0 <3.0.0").unwrap(),
        None
    );
    assert_eq!(
        parse_pubspec_lock::parse_pubspec_lock(
            "packages:\n  http:\n    version: \"1.0.0\"\n    source: hosted\nsdks:\n  dart: \">=3.0.0 <4.0.0\"\n      extra: x\n"
        )
        .unwrap(),
        vec![
            json!({"kind": "pub-package", "name": "http", "value": "1.0.0", "line": 3.0}),
            json!({"kind": "dart-sdk", "value": ">=3.0.0 <4.0.0", "line": 6.0})
        ]
    );
    let repo = TempTree::new("dart-fvm");
    repo.write(&[
        (".fvmrc", "{\n  \"flutter\": \"3.29.0\"\n}\n"),
        (
            "app/.fvm/fvm_config.json",
            "{\n  \"flutterSdkVersion\": \"3.29.1\"\n}\n",
        ),
        (
            "other/fvm_config.json",
            "{\n  \"flutterSdkVersion\": \"3.29.1\"\n}\n",
        ),
    ]);
    let flutter_rule = rule(json!({
        "id": "dart.flutter.old",
        "purl": "pkg:generic/flutter",
        "vers": "vers:semver/<3.30.0"
    }));
    let findings = dart::index::analyze_with_rules(&context(&repo.root()), &[flutter_rule])
        .unwrap()
        .findings;
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.location.path.as_str(), finding.location.line))
            .collect::<Vec<_>>(),
        vec![
            (".fvmrc", Some(2.0)),
            ("app/.fvm/fvm_config.json", Some(2.0))
        ]
    );
}

#[test]
fn elixir_and_declaration_detectors_preserve_fixture_findings() {
    let positive = TempTree::fixture("elixir-positive", "elixir/positive");
    let findings = elixir::index::scan(&context(&positive.root())).unwrap();
    assert_eq!(
        triples(&findings),
        vec![
            (
                "elixir.erlang.eol-25".to_owned(),
                ".tool-versions".to_owned(),
                2.0
            ),
            (
                "elixir.runtime.eol-1.14".to_owned(),
                ".tool-versions".to_owned(),
                2.0
            ),
            (
                "elixir.erlang.eol-25".to_owned(),
                ".tool-versions".to_owned(),
                3.0
            ),
            (
                "elixir.runtime.eol-1.14".to_owned(),
                "mix.exs".to_owned(),
                8.0
            ),
            (
                "elixir.package.fennec.retired".to_owned(),
                "mix.exs".to_owned(),
                15.0
            ),
            (
                "elixir.package.fennec.retired".to_owned(),
                "mix.lock".to_owned(),
                2.0
            ),
        ]
    );
    for name in ["negative", "zero", "malformed"] {
        let tree = TempTree::fixture(name, &format!("elixir/{name}"));
        assert!(
            elixir::index::scan(&context(&tree.root()))
                .unwrap()
                .is_empty()
        );
    }
    assert_eq!(
        parse_elixir_runtime::parse_tool_versions("elixir 1.14.5-otp-25\n").unwrap(),
        vec![
            json!({"kind": "elixir", "value": "1.14.5", "line": 1.0}),
            json!({"kind": "erlang", "value": "25", "line": 1.0}),
        ]
    );
    assert!(
        parse_elixir_runtime::parse_tool_versions("elixir 1.14.5 system\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_mix_exs::parse_mix_exs(
            "  elixir: \"1.14.5\" # pinned\n    {:fennec, \"~> 0.3.0\"}\n"
        )
        .unwrap()
        .len(),
        2
    );
    assert_eq!(
        parse_mix_lock::parse_mix_lock(
            "\"fennec\": {:hex, :fennec, \"0.3.0\", \"abc\", [:mix], [], \"hexpm\"},\n"
        )
        .unwrap()
        .len(),
        1
    );
    assert_eq!(
        parse_mix_exs::parse_mix_exs("\u{feff}  {:dep, \"~> 1.0}\"}\n").unwrap(),
        vec![json!({"kind": "package", "name": "dep", "value": "~> 1.0}", "line": 1.0})]
    );
    assert_eq!(
        parse_mix_lock::parse_mix_lock("\"dep\": {:hex, :dep, \"1.0}\"\n").unwrap(),
        vec![json!({"kind": "locked-package", "name": "dep", "value": "1.0}", "line": 1.0})]
    );
    assert_eq!(
        more_parse::parse_cpanfile("\u{feff}requires 'perl', '5.008001';\n").unwrap()[0]["value"],
        json!(">= 5.8.1")
    );
    let decoded = elixir::index::hex_package_rules(&[json!({"purl": "pkg:hex/a%2Db"})]).unwrap();
    assert!(decoded.contains_key("a-b"));
    let error = elixir::index::hex_package_rules(&[json!({"purl": "pkg:hex/a%+1"})]).unwrap_err();
    assert_eq!(error.name, "URIError");

    let game = TempTree::fixture("game-positive", "game-engines/positive");
    assert_eq!(
        triples(&game_engines::scan(&context(&game.root())).unwrap()),
        vec![
            (
                "infrastructure.godot.end-of-life-4.2".to_owned(),
                "project.godot".to_owned(),
                6.0
            ),
            (
                "infrastructure.unity.end-of-life-2021.3".to_owned(),
                "unity/ProjectSettings/ProjectVersion.txt".to_owned(),
                1.0
            ),
        ]
    );
    let more = TempTree::fixture("more-positive", "more-languages/positive");
    assert_eq!(
        triples(&more_languages::scan(&context(&more.root())).unwrap()),
        vec![
            (
                "infrastructure.julia.end-of-life-1.6".to_owned(),
                "Manifest.toml".to_owned(),
                1.0
            ),
            (
                "infrastructure.julia.end-of-life-1.6".to_owned(),
                "Project.toml".to_owned(),
                2.0
            ),
            (
                "infrastructure.perl.end-of-life-5.28".to_owned(),
                "cpanfile".to_owned(),
                1.0
            ),
            (
                "infrastructure.lua.end-of-life-5.3".to_owned(),
                "old-1.0-1.rockspec".to_owned(),
                3.0
            ),
            (
                "haskell.ghc.deprecated-9.4".to_owned(),
                "old.cabal".to_owned(),
                2.0
            ),
            (
                "haskell.ghc.deprecated-9.2".to_owned(),
                "stack.yaml".to_owned(),
                2.0
            ),
        ]
    );
    assert_eq!(
        parse_godot::parse_godot_project(
            "[application]\nconfig/features=PackedStringArray(\"4.2\")\n"
        )
        .unwrap(),
        vec![json!({"value": "4.2", "line": 2.0})]
    );
    assert_eq!(
        parse_unity::parse_unity_version("m_EditorVersion: 2021.3.45f1\n").unwrap(),
        vec![json!({"value": "2021.3.45", "line": 1.0})]
    );
    let cpan = more_parse::parse_cpanfile("requires 'perl', '5.008001';\n").unwrap();
    assert_eq!(cpan[0]["value"], json!(">= 5.8.1"));
    let julia =
        more_parse::parse_julia_project("[compat]\njulia = \"~1.6.2, ~1, =1.6.7, ^1.6\"").unwrap();
    assert_eq!(julia[0]["value"], json!("~> 1.6 || ^1 || 1.6.7 || ^1.6"));
    let cabal = more_parse::parse_cabal(
        "tested-with: GHC == { 9.2.8, 9.4.7 }\n  -- a comment\n  , GHC >= 9.4 && < 9.6\nname: x",
    )
    .unwrap();
    assert_eq!(
        cabal[0]["value"],
        json!("==9.2.8 || ==9.4.7 || >= 9.4   < 9.6")
    );
}

#[test]
fn swift_package_urls_match_whatwg_and_detector_identity() {
    for (url, expected) in [
        (
            "https://%65xample.com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://bücher.example/acme/demo.git",
            "pkg:swift/xn--bcher-kva.example/acme/demo",
        ),
        (
            "https://127.1/acme/demo.git",
            "pkg:swift/127.0.0.1/acme/demo",
        ),
        (
            "https://[0:0:0:0:0:0:0:1]/acme/demo.git",
            "pkg:swift/[::1]/acme/demo",
        ),
        (
            "https://0x7f.1/acme/demo.git",
            "pkg:swift/127.0.0.1/acme/demo",
        ),
        (
            "https://2130706433/acme/demo.git",
            "pkg:swift/127.0.0.1/acme/demo",
        ),
        (
            "https://[::ffff:127.0.0.1]/acme/demo.git",
            "pkg:swift/[::ffff:7f00:1]/acme/demo",
        ),
        (
            "https://[2001:DB8:0:0:0:0:0:1]/acme/demo.git",
            "pkg:swift/[2001:db8::1]/acme/demo",
        ),
        (
            "https://ｅxample.com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://example。com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://xn--a.example/acme/Example-Library.git",
            "pkg:swift/xn--a.example/acme/example-library",
        ),
        (
            "https://%78n--a.example/acme/Example-Library.git",
            "pkg:swift/xn--a.example/acme/example-library",
        ),
        (
            "https://xn--a.example/acme/a^b.git",
            "pkg:swift/xn--a.example/acme/a%5eb",
        ),
    ] {
        assert_eq!(
            swift::index::package_key(url),
            Some(expected.to_owned()),
            "{url}"
        );
    }
    for url in [
        "https://[invalid]/acme/demo.git",
        "https://256.1/acme/demo.git",
        "https://0x10000000000000000/acme/Example-Library.git",
        "https://xn--a.example.127/acme/Example-Library.git",
        "https://xn--a%2Fb.example/acme/Example-Library.git",
        "https://xn--a%40b.example/acme/Example-Library.git",
        "https://xn--a%5Cb.example/acme/Example-Library.git",
        "https://xn--a%20b.example/acme/Example-Library.git",
        "https://xn--a%25b.example/acme/Example-Library.git",
        "https://xn--a%00b.example/acme/Example-Library.git",
        "https://xn--a%7Fb.example/acme/Example-Library.git",
    ] {
        assert_eq!(swift::index::package_key(url), None, "{url}");
    }

    let manifest = |url: &str| {
        format!(
            "import PackageDescription\n\nlet package = Package(\n    name: \"Fixture\",\n    dependencies: [\n        .package(url: \"{url}\", exact: \"1.4.0\"),\n    ]\n)\n"
        )
    };
    let resolved = |url: &str| {
        format!(
            "{{\n  \"pins\" : [\n    {{\n      \"identity\" : \"example-library\",\n      \"kind\" : \"remoteSourceControl\",\n      \"location\" : \"{url}\",\n      \"state\" : {{\n        \"revision\" : \"0000000000000000000000000000000000000000\",\n        \"version\" : \"1.4.0\"\n      }}\n    }}\n  ],\n  \"version\" : 2\n}}\n"
        )
    };
    for (url, purl) in [
        (
            "https://%65xample.com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://bücher.example/acme/Example-Library.git",
            "pkg:swift/xn--bcher-kva.example/acme/example-library",
        ),
        (
            "https://127.1/acme/Example-Library.git",
            "pkg:swift/127.0.0.1/acme/example-library",
        ),
        (
            "https://ｅxample.com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://example。com/acme/Example-Library.git",
            "pkg:swift/example.com/acme/example-library",
        ),
        (
            "https://xn--a.example/acme/Example-Library.git",
            "pkg:swift/xn--a.example/acme/example-library",
        ),
        (
            "https://%78n--a.example/acme/Example-Library.git",
            "pkg:swift/xn--a.example/acme/example-library",
        ),
        (
            "https://xn--a.example/acme/a^b.git",
            "pkg:swift/xn--a.example/acme/a%5Eb",
        ),
    ] {
        let rule = rule(json!({
            "id": "swift.package.example-library.deprecated",
            "purl": purl,
            "vers": "vers:semver/<2.0.0"
        }));
        let repo = TempTree::new("swift-url-manifest");
        repo.write(&[("Package.swift", &manifest(url))]);
        let analysis =
            swift::index::analyze_with_rules(&context(&repo.root()), std::slice::from_ref(&rule))
                .unwrap();
        assert_eq!(analysis.findings.len(), 1, "{url}");
        assert_eq!(analysis.findings[0].location.path, "Package.swift");
        assert_eq!(analysis.findings[0].location.line, Some(6.0));

        let repo = TempTree::new("swift-url-resolved");
        repo.write(&[("Package.resolved", &resolved(url))]);
        let analysis =
            swift::index::analyze_with_rules(&context(&repo.root()), std::slice::from_ref(&rule))
                .unwrap();
        assert_eq!(analysis.findings.len(), 1, "{url}");
        assert_eq!(analysis.findings[0].location.path, "Package.resolved");
        assert_eq!(analysis.findings[0].location.line, Some(9.0));
    }
    for (url, purl) in [
        (
            "https://[invalid]/acme/demo.git",
            "pkg:swift/[invalid]/acme/demo",
        ),
        (
            "https://0x10000000000000000/acme/Example-Library.git",
            "pkg:swift/0x10000000000000000/acme/example-library",
        ),
        (
            "https://xn--a.example.127/acme/Example-Library.git",
            "pkg:swift/xn--a.example.127/acme/example-library",
        ),
        (
            "https://xn--a%2Fb.example/acme/Example-Library.git",
            "pkg:swift/xn--a/b.example/acme/example-library",
        ),
    ] {
        let invalid_rule = rule(json!({
            "id": "swift.package.invalid.deprecated",
            "purl": purl,
            "vers": "vers:semver/<2.0.0"
        }));
        let manifest_repo = TempTree::new("swift-url-invalid-manifest");
        manifest_repo.write(&[("Package.swift", &manifest(url))]);
        assert!(
            swift::index::analyze_with_rules(
                &context(&manifest_repo.root()),
                std::slice::from_ref(&invalid_rule),
            )
            .unwrap()
            .findings
            .is_empty(),
            "{url}"
        );
        let resolved_repo = TempTree::new("swift-url-invalid-resolved");
        resolved_repo.write(&[("Package.resolved", &resolved(url))]);
        assert!(
            swift::index::analyze_with_rules(
                &context(&resolved_repo.root()),
                std::slice::from_ref(&invalid_rule),
            )
            .unwrap()
            .findings
            .is_empty(),
            "{url}"
        );
    }
}

#[test]
fn swift_parsers_and_detector_cover_comments_xcode_and_packages() {
    let positive = TempTree::fixture("swift-positive", "swift/positive");
    let findings = swift::index::scan(&context(&positive.root())).unwrap();
    assert_eq!(
        triples(&findings),
        vec![(
            "swift.xcode.app-store-15-through-25".to_owned(),
            ".xcode-version".to_owned(),
            1.0
        )]
    );
    for name in ["negative", "zero", "malformed"] {
        let tree = TempTree::fixture(name, &format!("swift/{name}"));
        assert!(
            swift::index::scan(&context(&tree.root()))
                .unwrap()
                .is_empty()
        );
    }
    assert_eq!(
        parse_package_swift::strip_block_comments("a /* one /* two */ still */ b"),
        format!("a{}b", " ".repeat(27))
    );
    assert_eq!(
        parse_package_swift::blank_strings_and_line_comments("\"abc\n.package"),
        format!("\"{}\n.package", " ".repeat(3))
    );
    assert_eq!(
        parse_package_swift::parse_package_swift(
            "[.package(url: \"https://x/a\", from: \"1.0.0\"), .package(url: \"https://x/b\", exact: \"2.0.0\")]\n"
        )
        .unwrap()
        .len(),
        2
    );
    assert!(parse_package_swift::parse_package_swift(
        "/* outer /* inner .package(url: \"https://x/a\", from: \"1.0.0\") */ still */\n.package(url: \"https://x/b\", exact: \"2.0.0\")\n"
    )
    .unwrap()
    .iter()
    .all(|item| item["url"] == json!("https://x/b")));
    assert_eq!(
        parse_package_resolved::parse_package_resolved(
            "{\"pins\":[{\"identity\":\"swift-log\",\"location\":\"https://github.com/apple/swift-log.git\",\"state\":{\"version\":\"1.5.3\"}}]}"
        )
        .unwrap(),
        vec![json!({
            "identity": "swift-log",
            "value": "1.5.3",
            "location": "https://github.com/apple/swift-log.git",
            "line": 1
        })]
    );
    assert_eq!(
        parse_swift_toolchain::parse_swift_version("\n# pinned\n  5.9  \n").unwrap(),
        vec![json!({"value": "5.9", "line": 3.0})]
    );
    assert!(
        parse_swift_toolchain::parse_xcode_version("15.4\n16.2\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        swift::index::package_key("https://github.com/acme/Example-Library.git"),
        Some("pkg:swift/github.com/acme/example-library".to_owned())
    );
    assert_eq!(swift::index::package_key("file:///tmp/x"), None);
    assert_eq!(swift::index::package_key("local/Fixture"), None);
    assert_eq!(
        parse_package_swift::strip_block_comments("/*😀*/"),
        "      "
    );
    assert_eq!(
        parse_package_swift::blank_strings_and_line_comments("\"😀\""),
        "\"  \""
    );
    assert_eq!(
        parse_package_swift::parse_package_swift(
            "let s = \"😀\"; .package(url: \"https://x/a\", from: \"1.0.0\")\n"
        )
        .unwrap(),
        vec![
            json!({"kind": "package", "url": "https://x/a", "requirement": "from", "value": "1.0.0", "line": 1.0})
        ]
    );
    assert_eq!(
        parse_package_swift::parse_package_swift(
            "/*😀*/ .package(url: \"https://x/a\", from: \"1.0.0\")\n"
        )
        .unwrap()
        .len(),
        1
    );
    assert_eq!(
        swift::index::package_key("https://github.com:443/acme/Example-Library.git"),
        Some("pkg:swift/github.com/acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("http://github.com:80/acme/Example-Library"),
        Some("pkg:swift/github.com/acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com:8443/acme/Example-Library"),
        Some("pkg:swift/github.com:8443/acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com/x/../acme/./Example-Library.git"),
        Some("pkg:swift/github.com/acme/example-library".to_owned())
    );
    for url in [
        "https:/github.com/acme/Example-Library",
        "https:github.com/acme/Example-Library",
    ] {
        assert_eq!(
            swift::index::package_key(url),
            Some("pkg:swift/github.com/acme/example-library".to_owned()),
            "{url}"
        );
    }
    assert_eq!(
        swift::index::package_key("https://github.com/acme/My Lib"),
        Some("pkg:swift/github.com/acme/my%20lib".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com//acme/Example-Library.git"),
        Some("pkg:swift/github.com//acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com/acme/%2e%2e/Example-Library.git"),
        Some("pkg:swift/github.com/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com:/acme/Example-Library"),
        Some("pkg:swift/github.com/acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com:65536/acme/Example-Library"),
        None
    );
    assert_eq!(
        swift::index::package_key("https://github.com:65535/acme/Example-Library"),
        Some("pkg:swift/github.com:65535/acme/example-library".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com/acme/repo\u{00a0}"),
        Some("pkg:swift/github.com/acme/repo%c2%a0".to_owned())
    );
    assert_eq!(
        swift::index::package_key("https://github.com/acme/re\npo"),
        Some("pkg:swift/github.com/acme/repo".to_owned())
    );

    assert_eq!(
        parse_xcode_project::parse_xcode_project_ios_deployment_targets(&xcode_project("12.0"))
            .unwrap()
            .len(),
        1
    );
    assert!(
        parse_xcode_project::parse_xcode_project_ios_deployment_targets(&xcode_project(
            "$(IOS_DEPLOYMENT_TARGET)"
        ))
        .unwrap()
        .is_empty()
    );

    let repo = TempTree::new("swift-injected");
    let manifest = "import PackageDescription\nlet package = Package(\n  dependencies: [\n    .package(url: \"https://github.com/acme/Example-Library.git\", exact: \"1.4.0\"),\n  ]\n)\n";
    repo.write(&[("Package.swift", manifest), ("Sub/Package.swift", manifest)]);
    let package_rule = rule(json!({
        "id": "swift.package.example-library.deprecated",
        "purl": "pkg:swift/github.com/acme/example-library",
        "vers": "vers:semver/<2.0.0"
    }));
    let findings = swift::index::analyze_with_rules(&context(&repo.root()), &[package_rule])
        .unwrap()
        .findings;
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.location.path.as_str(), finding.location.line))
            .collect::<Vec<_>>(),
        vec![
            ("Package.swift", Some(4.0)),
            ("Sub/Package.swift", Some(4.0))
        ]
    );
}

fn xcode_project(deployment: &str) -> String {
    let app = "A".repeat(24);
    let list = "B".repeat(24);
    let config = "C".repeat(24);
    [
        format!("\t\t{app} = {{"),
        "\t\t\tisa = PBXNativeTarget;".to_owned(),
        "\t\t\tproductType = \"com.apple.product-type.application\";".to_owned(),
        format!("\t\t\tbuildConfigurationList = {list};"),
        "\t\t};".to_owned(),
        format!("\t\t{list} = {{"),
        "\t\t\tisa = XCConfigurationList;".to_owned(),
        "\t\t\tbuildConfigurations = (".to_owned(),
        format!("\t\t\t\t{config},"),
        "\t\t\t);".to_owned(),
        "\t\t};".to_owned(),
        format!("\t\t{config} = {{"),
        "\t\t\tisa = XCBuildConfiguration;".to_owned(),
        "\t\t\tbuildSettings = {".to_owned(),
        format!("\t\t\t\tIPHONEOS_DEPLOYMENT_TARGET = {deployment};"),
        "\t\t\t};".to_owned(),
        "\t\t};".to_owned(),
    ]
    .join("\n")
}

#[test]
fn dart_sdk_helpers_and_analyzer_match_the_published_rules() {
    assert!(dart_sdk::matches_dart_constraint("0.3.2", "^0.3.2").unwrap());
    assert!(!dart_sdk::matches_dart_constraint("0.4.0", "^0.3.2").unwrap());
    assert!(dart_sdk::matches_dart_constraint("3.6.0-beta.1", ">=3.0.0 <4.0.0").unwrap());
    assert!(dart_sdk::matches_dart_constraint("3.6.0-alpha", "<3.6.0-beta").unwrap());
    assert!(dart_sdk::matches_dart_constraint("3.6.0-1", "<3.6.0-alpha").unwrap());
    assert!(dart_sdk::matches_dart_constraint("3.6.0-1.2", "<3.6.0-1.3").unwrap());
    assert!(dart_sdk::matches_dart_constraint("3.6.0+build.2", "3.6.0").unwrap());
    assert!(!dart_sdk::matches_dart_constraint("not-a-version", "any").unwrap());
    assert_eq!(
        dart_sdk::parse_target_version("3.5").unwrap(),
        Some(json!({
            "text": "3.5.0",
            "version": {"major": 3.0, "minor": 5.0, "patch": 0.0, "prerelease": []}
        }))
    );
    assert_eq!(dart_sdk::parse_target_version("latest").unwrap(), None);
    assert_eq!(
        dart_sdk::caret_upper(&json!({"major": 0, "minor": 3, "patch": 2, "prerelease": []}))
            .unwrap(),
        json!({"major": 0.0, "minor": 4.0, "patch": 0.0, "prerelease": []})
    );
    assert_eq!(
        dart_sdk::parse_version("3.6.0-beta.1").unwrap(),
        Some(json!({"major": 3.0, "minor": 6.0, "patch": 0.0, "prerelease": ["beta", "1"]}))
    );

    let blocked = TempTree::fixture("dart-sdk-lock", "upgrade/dart-sdk/lock-blocked");
    let issues = dart_sdk::dart_sdk_analyzer_analyze(
        &blocked.root(),
        &json!({"runtime": "dart", "version": "3.5"}),
    )
    .unwrap();
    assert_eq!(
        issues,
        vec![json!({
            "analyzer": "dart-sdk",
            "level": "blocker",
            "subject": "resolved package set",
            "path": "pubspec.lock",
            "line": 11.0,
            "reason": "The resolved package set requires Dart >=3.6.0 <4.0.0, which excludes 3.5.0.",
            "evidence": {"kind": "lockfile", "value": ">=3.6.0 <4.0.0"}
        })]
    );
    let flutter = TempTree::fixture("dart-sdk-flutter", "upgrade/dart-sdk/flutter");
    let issues = dart_sdk::dart_sdk_analyzer_analyze(
        &flutter.root(),
        &json!({"runtime": "flutter", "version": "3.16"}),
    )
    .unwrap();
    assert_eq!(
        issues[0]["reason"],
        json!("The resolved package set requires Flutter >=3.19.0, which excludes 3.16.0.")
    );
    let unknown = TempTree::fixture("dart-sdk-unknown", "upgrade/dart-sdk/unknown");
    let issues = dart_sdk::dart_sdk_analyzer_analyze(
        &unknown.root(),
        &json!({"runtime": "dart", "version": "3.5"}),
    )
    .unwrap();
    assert_eq!(
        issues,
        vec![json!({
            "analyzer": "dart-sdk",
            "level": "unknown",
            "subject": "Dart SDK",
            "path": "pubspec.lock",
            "reason": "Neither pubspec.lock nor pubspec.yaml records a Dart SDK bound, so 3.5.0 cannot be checked.",
            "evidence": {"kind": "lockfile", "value": "sdks"}
        })]
    );
    assert!(dart_sdk::dart_sdk_analyzer_applies(&unknown.root()).unwrap());
    let empty = TempTree::new("dart-sdk-empty");
    assert!(!dart_sdk::dart_sdk_analyzer_applies(&empty.root()).unwrap());
}

struct FixedUsageBoundary {
    analyses: HashMap<String, Vec<SourceUsage>>,
    dynamic: Vec<Value>,
}

impl SpecialUsageBoundary for FixedUsageBoundary {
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

    fn find_dart_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dynamic.clone())
    }

    fn find_swift_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dynamic.clone())
    }
}

fn usage(kind: &str, language: &str, path: &str, line: f64, symbol: &str) -> SourceUsage {
    serde_json::from_value(json!({
        "kind": kind,
        "language": language,
        "symbol": symbol,
        "location": {"path": path, "line": line, "column": 1},
        "excerpt": symbol,
    }))
    .unwrap()
}

#[test]
fn deferred_usage_boundary_attaches_usages_and_keeps_dynamic_references() {
    let repo = TempTree::new("dart-usage-boundary");
    repo.write(&[("pubspec.yaml", "dependencies:\n  example_widgets: ^2.1.0\n")]);
    let finding_id = "dart.package.example-widgets.discontinued:pubspec.yaml:2";
    let mut analyses = HashMap::new();
    analyses.insert(
        finding_id.to_owned(),
        vec![
            usage("import", "dart", "lib/main.dart", 1.0, "example_widgets"),
            usage(
                "call",
                "dart",
                "lib/main.dart",
                2.0,
                "example_widgets.fetch",
            ),
        ],
    );
    let boundary = FixedUsageBoundary {
        analyses,
        dynamic: vec![json!({
            "path": "lib/dynamic.dart",
            "line": 1,
            "column": 15,
            "reference": "void main() { Function.apply(callback, args); }",
            "reason": "the runtime lookup cannot be attributed statically to a Dart package or API"
        })],
    };
    let package_rule = rule(json!({
        "id": "dart.package.example-widgets.discontinued",
        "purl": "pkg:pub/example_widgets",
        "usage": [
            {"kind": "import", "language": "dart", "module": "example_widgets"},
            {"kind": "call", "language": "dart", "module": "example_widgets", "targets": ["fetch"]}
        ]
    }));
    let analysis = dart::index::analyze_with_rules_and_usage(
        &context(&repo.root()),
        &[package_rule],
        &boundary,
    )
    .unwrap();
    assert_eq!(analysis.findings.len(), 1);
    let finding = &analysis.findings[0];
    assert_eq!(finding.id, finding_id);
    assert_eq!(finding.usages.as_ref().unwrap().len(), 2);
    assert_eq!(finding.impact.as_ref().unwrap().usage_count, 2.0);
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "dart");
    assert_eq!(analysis.unclassified[0].location.path, "lib/dynamic.dart");
    assert_eq!(analysis.unclassified[0].location.column, Some(15.0));

    let swift_repo = TempTree::new("swift-usage-boundary");
    swift_repo.write(&[(
        "Package.resolved",
        "{\"pins\":[{\"identity\":\"example-library\",\"location\":\"https://github.com/acme/example-library\",\"state\":{\"version\":\"1.4.0\"}}]}",
    )]);
    let swift_id = "swift.package.example-library.deprecated:Package.resolved:1";
    let mut swift_analyses = HashMap::new();
    swift_analyses.insert(
        swift_id.to_owned(),
        vec![usage(
            "import",
            "swift",
            "Sources/App.swift",
            1.0,
            "ExampleLibrary",
        )],
    );
    let swift_boundary = FixedUsageBoundary {
        analyses: swift_analyses,
        dynamic: vec![json!({
            "path": "Sources/Dynamic.swift",
            "line": 1,
            "column": 12,
            "reference": "let type = NSClassFromString(runtimeName)",
            "reason": "the runtime lookup cannot be attributed statically to a Swift package or API"
        })],
    };
    let swift_rule = rule(json!({
        "id": "swift.package.example-library.deprecated",
        "purl": "pkg:swift/github.com/acme/example-library",
        "vers": "vers:semver/<2.0.0",
        "usage": [{"kind": "import", "language": "swift", "module": "ExampleLibrary"}]
    }));
    let analysis = swift::index::analyze_with_rules_and_usage(
        &context(&swift_repo.root()),
        &[swift_rule],
        &swift_boundary,
    )
    .unwrap();
    assert_eq!(analysis.findings[0].id, swift_id);
    assert_eq!(analysis.findings[0].usages.as_ref().unwrap().len(), 1);
    assert_eq!(analysis.unclassified[0].component, "swift");
    assert_eq!(
        analysis.unclassified[0].location.path,
        "Sources/Dynamic.swift"
    );
}

#[test]
fn production_usage_boundary_uses_source_usage_for_dart_and_swift() {
    let dart_repo = TempTree::new("dart-usage-production");
    dart_repo.write(&[
        (
            "pubspec.yaml",
            "dependencies:\n  example_widgets: ^2.1.0\n",
        ),
        (
            "lib/main.dart",
            "import 'package:example_widgets/example_widgets.dart' as ew;\nvoid main() { ew.fetch(url); }\n",
        ),
        (
            "lib/dynamic.dart",
            "void main() { Function.apply(callback, args); }\n",
        ),
    ]);
    let dart_rule = rule(json!({
        "id": "dart.package.example-widgets.discontinued",
        "purl": "pkg:pub/example_widgets",
        "usage": [
            {"kind": "import", "language": "dart", "module": "example_widgets"},
            {"kind": "call", "language": "dart", "module": "example_widgets", "targets": ["fetch"]}
        ]
    }));
    let analysis = dart::index::analyze_with_rules(
        &context(&dart_repo.root()),
        std::slice::from_ref(&dart_rule),
    )
    .unwrap();
    assert_eq!(analysis.findings.len(), 1);
    let finding = &analysis.findings[0];
    assert_eq!(finding.usages.as_ref().unwrap().len(), 2);
    assert_eq!(finding.impact.as_ref().unwrap().usage_count, 2.0);
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "dart");
    assert_eq!(analysis.unclassified[0].location.path, "lib/dynamic.dart");
    assert_eq!(analysis.unclassified[0].location.column, Some(15.0));
    assert!(
        analysis.unclassified[0]
            .reference
            .contains("Function.apply(callback, args)")
    );

    let swift_repo = TempTree::new("swift-usage-production");
    swift_repo.write(&[
        (
            "Package.resolved",
            "{\"pins\":[{\"identity\":\"example-library\",\"location\":\"https://github.com/acme/example-library\",\"state\":{\"version\":\"1.4.0\"}}]}",
        ),
        (
            "Sources/App.swift",
            "import ExampleLibrary\nExampleLibrary.Client.request()\n",
        ),
        (
            "Sources/Dynamic.swift",
            "let type = NSClassFromString(runtimeName)\n",
        ),
    ]);
    let swift_rule = rule(json!({
        "id": "swift.package.example-library.deprecated",
        "purl": "pkg:swift/github.com/acme/example-library",
        "vers": "vers:semver/<2.0.0",
        "usage": [{"kind": "import", "language": "swift", "module": "ExampleLibrary"}]
    }));
    let analysis = swift::index::analyze_with_rules(
        &context(&swift_repo.root()),
        std::slice::from_ref(&swift_rule),
    )
    .unwrap();
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(analysis.findings[0].usages.as_ref().unwrap().len(), 1);
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "swift");
    assert_eq!(
        analysis.unclassified[0].location.path,
        "Sources/Dynamic.swift"
    );
    assert!(
        analysis.unclassified[0]
            .reference
            .contains("NSClassFromString(runtimeName)")
    );
}

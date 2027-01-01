mod package_common;

use offing::port::compat_check::facts::{
    FactExtra, RepositoryFile, VersionFact, collect_version_facts, fact, incompatibility, line_of,
    nearest, open_repository, table_purls, versions_of,
};
use offing::port::detectors::ruby::parse_gemspec::parse_gemspec;
use offing::port::drift::dockerfile_arg::arg_images;
use offing::port::drift::dotnet::align as align_dotnet;
#[cfg(unix)]
use offing::port::drift::dotnet::collect as collect_dotnet;
use offing::port::drift::go::collect as collect_go;
use offing::port::drift::index::{
    DRIFT_COLLECTORS, analyze_drift, compare_releases, lowest_in_scope, scope_contains,
};
use offing::port::drift::java::{align as align_java, setup_java_versions};
use offing::port::drift::nodejs::NODEJS_DRIFT_COLLECTOR;
use offing::port::drift::php::{align as align_php, setup_php_versions};
use offing::port::drift::python::{
    align as align_python, collect as collect_python, setup_python_versions,
};
use offing::port::drift::ruby::{
    align as align_ruby, collect as collect_ruby, setup_ruby_versions,
};
#[cfg(unix)]
use offing::port::drift::rust::collect as collect_rust;
use offing::port::drift::terraform::collect as collect_terraform;
use offing::port::drift::types::{DriftCollector, PinKind, RuntimePin, js_pattern, js_regex};
use offing::port::required::CoreResult;
use offing::types::{IncompatibilityDomain, IncompatibilitySource, SourceLocation};
use package_common::TempRepo;
use serde_json::json;

fn pin(path: &str, line: usize, source: &str, raw: &str, kind: PinKind) -> RuntimePin {
    RuntimePin::new(path, line, source, raw, kind)
}

fn released(mut pin: RuntimePin, release: &str) -> RuntimePin {
    pin.release = Some(release.to_owned());
    pin
}

fn collector(
    runtime: &'static str,
    collect: fn(&str) -> CoreResult<Vec<RuntimePin>>,
) -> DriftCollector {
    DriftCollector {
        runtime,
        collect,
        align: None,
    }
}

fn drift_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(vec![
        released(pin("z.txt", 4, "z", "22", PinKind::Pin), "22"),
        released(pin("a.txt", 2, "a", "18", PinKind::Pin), "18"),
        released(pin("a.txt", 1, "a", "18.19.0", PinKind::Pin), "18"),
    ])
}

fn agreeing_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(vec![
        released(pin("a", 1, "a", "18.17.0", PinKind::Pin), "18"),
        released(pin("b", 1, "b", "18", PinKind::Pin), "18"),
    ])
}

fn floor_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(vec![
        released(pin("image", 1, "image", "18", PinKind::Pin), "18"),
        released(pin("minimum", 1, "minimum", "20", PinKind::Floor), "20"),
        released(pin("other", 2, "other", "18.1", PinKind::Floor), "18"),
    ])
}

fn unresolved_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut channel = pin("a", 1, "a", "lts/*", PinKind::Pin);
    channel.unresolved = Some("`lts/*` names a channel, not a release".to_owned());
    let mut range = pin("b", 2, "b", ">=18", PinKind::Floor);
    range.unresolved = Some("a range is not a release".to_owned());
    Ok(vec![channel, range])
}

fn python_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(vec![released(
        pin("a", 1, "a", "3.12", PinKind::Pin),
        "3.12",
    )])
}

fn go_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(vec![released(
        pin("b", 1, "b", "1.22", PinKind::Pin),
        "1.22",
    )])
}

fn empty_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(Vec::new())
}

fn matrix_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    let group = Some("matrix:v@1".to_owned());
    let mut first = released(
        pin("ci.yml", 4, "actions/setup-go matrix", "1.21", PinKind::Pin),
        "1.21",
    );
    first.group = group.clone();
    let mut second = released(
        pin("ci.yml", 4, "actions/setup-go matrix", "1.22", PinKind::Pin),
        "1.22",
    );
    second.group = group;
    Ok(vec![first, second])
}

fn matrix_with_pin(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = matrix_pins("")?;
    pins.push(released(
        pin(".go-version", 1, ".go-version", "1.22.0", PinKind::Pin),
        "1.22",
    ));
    Ok(pins)
}

fn matrix_with_clash(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = matrix_pins("")?;
    pins.push(released(
        pin(".go-version", 1, ".go-version", "1.25.0", PinKind::Pin),
        "1.25",
    ));
    Ok(pins)
}

fn scoped_pins(_root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut root = released(
        pin(
            "main.tf",
            1,
            "terraform required_version",
            ">=1.5",
            PinKind::Floor,
        ),
        "1.5",
    );
    root.scope = Some(".".to_owned());
    let mut module = released(
        pin(
            "modules/a/main.tf",
            1,
            "terraform required_version",
            ">=1.8",
            PinKind::Floor,
        ),
        "1.8",
    );
    module.scope = Some("modules/a".to_owned());
    let mut module_pin = released(
        pin(
            "modules/a/.terraform-version",
            1,
            ".terraform-version",
            "1.9",
            PinKind::Pin,
        ),
        "1.9",
    );
    module_pin.scope = Some("modules/a".to_owned());
    let mut other_pin = released(
        pin(
            "modules/b/.terraform-version",
            1,
            ".terraform-version",
            "1.2",
            PinKind::Pin,
        ),
        "1.2",
    );
    other_pin.scope = Some("modules/b".to_owned());
    Ok(vec![root, module, module_pin, other_pin])
}

#[test]
fn analyze_drift_orders_pins_releases_and_reports_drift() {
    let ids: Vec<&str> = DRIFT_COLLECTORS
        .iter()
        .map(|collector| collector.runtime)
        .collect();
    assert_eq!(
        ids,
        [
            "go",
            "python",
            "rust",
            "dotnet",
            "java",
            "ruby",
            "nodejs",
            "terraform",
            "php",
            "elixir",
            "erlang"
        ]
    );
    let report = analyze_drift("/repo", Some(&[collector("example", drift_pins)])).unwrap();
    assert_eq!(report.schema_version, "offing.drift.v1");
    let runtime = &report.runtimes[0];
    let order: Vec<String> = runtime
        .pins
        .iter()
        .map(|entry| format!("{}:{}", entry.path, entry.line))
        .collect();
    assert_eq!(order, ["a.txt:1", "a.txt:2", "z.txt:4"]);
    assert_eq!(runtime.releases, ["18", "22"]);
    assert!(runtime.drifted);

    let report = analyze_drift("/repo", Some(&[collector("example", agreeing_pins)])).unwrap();
    assert!(!report.runtimes[0].drifted);
    assert_eq!(report.runtimes[0].releases, ["18"]);
}

#[test]
fn analyze_drift_floor_conflicts_and_unresolved_values() {
    let report = analyze_drift("/repo", Some(&[collector("example", floor_pins)])).unwrap();
    let runtime = &report.runtimes[0];
    assert!(!runtime.drifted);
    let conflicts: Vec<&str> = runtime
        .floor_conflicts
        .iter()
        .map(|entry| entry.raw.as_str())
        .collect();
    assert_eq!(conflicts, ["20"]);

    let report = analyze_drift("/repo", Some(&[collector("example", unresolved_pins)])).unwrap();
    let runtime = &report.runtimes[0];
    assert!(runtime.releases.is_empty());
    assert!(!runtime.drifted);
    assert!(runtime.floor_conflicts.is_empty());
    assert_eq!(
        runtime.pins[0].unresolved.as_deref(),
        Some("`lts/*` names a channel, not a release")
    );
}

#[test]
fn analyze_drift_omits_empty_runtimes_and_sorts_ids() {
    let report = analyze_drift(
        "/repo",
        Some(&[
            collector("python", python_pins),
            collector("empty", empty_pins),
            collector("go", go_pins),
        ]),
    )
    .unwrap();
    let ids: Vec<&str> = report
        .runtimes
        .iter()
        .map(|runtime| runtime.runtime.as_str())
        .collect();
    assert_eq!(ids, ["go", "python"]);
}

#[test]
fn analyze_drift_treats_grouped_pins_as_alternatives() {
    let report = analyze_drift("/repo", Some(&[collector("go", matrix_pins)])).unwrap();
    assert!(!report.runtimes[0].drifted);
    assert_eq!(report.runtimes[0].releases, ["1.21", "1.22"]);
    let report = analyze_drift("/repo", Some(&[collector("go", matrix_with_pin)])).unwrap();
    assert!(!report.runtimes[0].drifted);
    let report = analyze_drift("/repo", Some(&[collector("go", matrix_with_clash)])).unwrap();
    assert!(report.runtimes[0].drifted);
}

#[test]
fn scoped_floor_conflicts_use_the_nearest_applicable_scope() {
    assert!(scope_contains(".", "modules/a"));
    assert!(scope_contains("modules", "modules/a"));
    assert!(!scope_contains("modules", "module"));
    assert!(!scope_contains("modules/a", "modules"));
    let pins = scoped_pins("").unwrap();
    let pinned: Vec<RuntimePin> = pins
        .iter()
        .filter(|pin| pin.kind == PinKind::Pin)
        .cloned()
        .collect();
    assert_eq!(
        lowest_in_scope(Some("modules/a"), &pinned).as_deref(),
        Some("1.9")
    );
    assert_eq!(lowest_in_scope(Some("other"), &pinned), None);
    assert_eq!(
        lowest_in_scope(Some("modules/b"), &pinned).as_deref(),
        Some("1.2")
    );
    assert_eq!(lowest_in_scope(None, &pinned), None);
    let report = analyze_drift("/repo", Some(&[collector("terraform", scoped_pins)])).unwrap();
    let conflicts: Vec<&str> = report.runtimes[0]
        .floor_conflicts
        .iter()
        .map(|entry| entry.raw.as_str())
        .collect();
    assert_eq!(conflicts, [">=1.5"]);
}

#[test]
fn js_pattern_translation_preserves_js_whitespace_and_dot_semantics() {
    let pattern = r"^(\s*elixir\s+)([^\s#]+)(\s*(?:#.*)?)$";
    let regex = js_regex(pattern).unwrap();
    assert!(regex.is_match("elixir 1.17-otp-27"));
    assert!(js_pattern(r"^\s*$").contains(r"\x{FEFF}"));
    let image = js_regex(r#"(\brust:)([^\s"']+)"#).unwrap();
    let captured = image
        .captures("FROM rust:1.80.0 AS build")
        .and_then(|captures| captures.get(0))
        .map(|matched| matched.as_str().to_owned());
    assert_eq!(captured.as_deref(), Some("rust:1.80.0"));
    let dot = js_regex(r"^a.*$").unwrap();
    assert!(dot.is_match("a"));
    assert!(!dot.is_match("a\r"));
    assert!(!dot.is_match("a\n"));
    assert!(!dot.is_match("a\u{2028}"));
    assert!(!dot.is_match("a\u{2029}"));
    assert!(js_regex(r"^\s*$").unwrap().is_match("\u{feff}"));
    assert!(js_regex(r"^\d+$").unwrap().is_match("123"));
    assert!(!js_regex(r"^\d+$").unwrap().is_match("１２"));
}

#[test]
fn compare_releases_orders_numeric_parts_and_falls_back_to_text() {
    assert_eq!(compare_releases("3.9", "3.11"), -2.0);
    assert_eq!(compare_releases("1.2", "1.2.0"), 0.0);
    assert!(compare_releases("1.21", "1.22") < 0.0);
    assert!(compare_releases("lts", "main") < 0.0);
    assert_eq!(compare_releases("0x10", "16"), 0.0);
    assert_eq!(compare_releases("0x10", "17"), -1.0);
}

#[test]
fn analyze_drift_is_deterministic() {
    let first = analyze_drift("/repo", Some(&[collector("example", drift_pins)])).unwrap();
    let second = analyze_drift("/repo", Some(&[collector("example", drift_pins)])).unwrap();
    assert_eq!(first, second);
}

#[test]
fn gemspec_parser_handles_quotes_requirement_new_comments_and_junk() {
    let single = parse_gemspec("s.required_ruby_version = '~> 3.1'\n");
    assert_eq!(
        serde_json::to_value(single).unwrap(),
        json!([{ "value": "~> 3.1", "line": 1 }])
    );
    let requirement =
        parse_gemspec("spec.required_ruby_version = Gem::Requirement.new(\">= 3.1.0\") # pinned\n");
    assert_eq!(
        serde_json::to_value(requirement).unwrap(),
        json!([{ "value": ">= 3.1.0", "line": 1 }])
    );
    assert!(parse_gemspec("spec.required_ruby_version = ENV[\"RUBY_VERSION\"]\n").is_empty());
    assert!(parse_gemspec("spec.required_ruby_version = \">= #{MINIMUM}\"\n").is_empty());
    assert!(parse_gemspec("spec.required_ruby_version = \">= 3.1.0\".freeze\n").is_empty());
    assert!(
        parse_gemspec("spec.required_ruby_version = Gem::Requirement.new(\">= 3.1.0\", \"< 4\")\n")
            .is_empty()
    );
    let crlf = parse_gemspec(
        "Gem::Specification.new do |spec|\r\n  spec.required_ruby_version = \">= 3.1.0\"\r\nend\r\n",
    );
    assert_eq!(
        serde_json::to_value(crlf).unwrap(),
        json!([{ "value": ">= 3.1.0", "line": 2 }])
    );
    let multiple = parse_gemspec(
        "spec.required_ruby_version = \">= 3.1.0\"\ns.required_ruby_version = \"~> 3.2\"\n",
    );
    assert_eq!(
        serde_json::to_value(multiple).unwrap(),
        json!([
            { "value": ">= 3.1.0", "line": 1 },
            { "value": "~> 3.2", "line": 2 }
        ])
    );
    assert!(parse_gemspec("spec.required_ruby_version = \">= 3.1.0\"\r").is_empty());
    assert_eq!(
        serde_json::to_value(parse_gemspec(
            "\u{feff}spec.required_ruby_version = \">= 3.1.0\""
        ))
        .unwrap(),
        json!([{ "value": ">= 3.1.0", "line": 1 }])
    );
    assert!(parse_gemspec("spec.required_ruby_version = \">= 3.1.0\" # ok\u{2028}x").is_empty());
    for junk in [
        "spec.required_ruby_version = \">= 3.1.0\n",
        "spec.required_ruby_version = Gem::Requirement.new(\">= 3.1.0\n",
        "\u{0}\u{1}",
        "\u{feff}",
        "}}}",
        "\r\n\r\n",
    ] {
        assert!(parse_gemspec(junk).is_empty());
    }
    assert!(parse_gemspec(&"x".repeat(65537)).is_empty());
    let long_line = format!(
        "{}\nspec.required_ruby_version = \">= 3.1.0\"\n",
        "x".repeat(2049)
    );
    assert_eq!(
        serde_json::to_value(parse_gemspec(&long_line)).unwrap(),
        json!([{ "value": ">= 3.1.0", "line": 2 }])
    );
}

#[test]
fn dockerfile_arg_images_only_reports_arguments_a_from_uses() {
    let images = vec!["node".to_owned()];
    let found = arg_images(
        "ARG NODE=18\nFROM node:${NODE}-alpine\nARG UNUSED=3\n",
        &images,
    );
    assert_eq!(
        serde_json::to_value(found).unwrap(),
        json!([{ "line": 1, "value": "18" }])
    );
    let whole = arg_images("ARG BASE=node:18\nFROM ${BASE}\n", &images);
    assert_eq!(
        serde_json::to_value(whole).unwrap(),
        json!([{ "line": 1, "value": "node:18" }])
    );
    let other = arg_images("ARG VER=1.2\nFROM golang:${VER}\n", &["node".to_owned()]);
    assert!(other.is_empty());
    let lowercase = arg_images("arg NODE=18\nfrom node:${NODE}\n", &images);
    assert_eq!(
        serde_json::to_value(lowercase).unwrap(),
        json!([{ "line": 1, "value": "18" }])
    );
    let bom = arg_images("\u{feff}ARG NODE=18\nFROM node:${NODE}\n", &images);
    assert_eq!(
        serde_json::to_value(bom).unwrap(),
        json!([{ "line": 1, "value": "18" }])
    );
}

#[test]
fn collector_releases_keep_leading_zeroes_as_written() {
    let go = TempRepo::with_files("go-zero", &[(".go-version", "01.02\n")]);
    assert_eq!(
        serde_json::to_value(collect_go(go.path()).unwrap()).unwrap(),
        json!([{
            "path": ".go-version",
            "line": 1,
            "source": ".go-version",
            "raw": "01.02",
            "kind": "pin",
            "release": "01.02"
        }])
    );
    let ruby = TempRepo::with_files("ruby-zero", &[(".ruby-version", "3.02\n")]);
    assert_eq!(
        serde_json::to_value(collect_ruby(ruby.path()).unwrap()).unwrap(),
        json!([{
            "path": ".ruby-version",
            "line": 1,
            "source": ".ruby-version",
            "raw": "3.02",
            "kind": "pin",
            "release": "3.02"
        }])
    );
    let terraform = TempRepo::with_files("tf-zero", &[(".terraform-version", "01.09.0\n")]);
    assert_eq!(
        serde_json::to_value(collect_terraform(terraform.path()).unwrap()).unwrap(),
        json!([{
            "path": ".terraform-version",
            "line": 1,
            "source": ".terraform-version",
            "raw": "01.09.0",
            "kind": "pin",
            "scope": ".",
            "release": "01.09"
        }])
    );
}

#[test]
fn align_rejects_crlf_line_endings_like_the_typescript_regexes() {
    let node = released(
        pin("Dockerfile", 1, "Dockerfile FROM", "18", PinKind::Pin),
        "18",
    );
    let node_align = NODEJS_DRIFT_COLLECTOR.align.unwrap();
    assert_eq!(node_align(&node, "FROM node:18\r", "20"), None);
    let pipfile = pin("Pipfile", 1, "Pipfile requires", "3.11", PinKind::Pin);
    assert_eq!(
        align_python(&pipfile, "python_version = \"3.11\" # x\r", "3.12"),
        None
    );
    let php = pin(".php-version", 1, ".php-version", "php-8.2", PinKind::Pin);
    assert_eq!(
        align_php(&php, "php-8.2\r", "8.3"),
        Some("php-8.3".to_owned())
    );
}

#[test]
fn java_align_handles_all_punctuation_tokens_without_panicking() {
    let pin = released(
        pin("Dockerfile", 1, "Dockerfile FROM", "8", PinKind::Pin),
        "8",
    );
    assert_eq!(
        align_java(&pin, "FROM ,, openjdk:8", "17"),
        Some("FROM ,, openjdk:17".to_owned())
    );
    assert_eq!(align_java(&pin, "FROM ,,, openjdk:7", "17"), None);
}

#[test]
fn invalid_python_toml_rejects_collection() {
    let repo = TempRepo::with_files(
        "bad-toml",
        &[
            ("Pipfile", "[requires\npython_version = \"3.11\"\n"),
            (".python-version", "3.12\n"),
        ],
    );
    assert!(collect_python(repo.path()).is_err());
    let pyproject = TempRepo::with_files(
        "bad-pyproject",
        &[
            ("pyproject.toml", "[project\nrequires-python = \">=3.12\"\n"),
            (".python-version", "3.12\n"),
        ],
    );
    assert!(collect_python(pyproject.path()).is_err());
}

#[test]
fn workflow_setup_helpers_report_matrix_direct_and_expression_values() {
    let python_workflow = "jobs:\n  build:\n    strategy:\n      matrix:\n        python: ['3.9', '3.10']\n    steps:\n      - uses: actions/setup-python@v5\n        with:\n          python-version: ${{ matrix.python }}\n  other:\n    steps:\n      - uses: actions/setup-python@v5\n        with:\n          python-version: 3.12\n      - uses: actions/checkout@v4\n        with:\n          python-version: 3.8\n      - uses: actions/setup-python@v5\n        with:\n          python-version: ${{ inputs.python }}\n";
    assert_eq!(
        serde_json::to_value(setup_python_versions(python_workflow)).unwrap(),
        json!([
            { "value": "3.9", "line": 5, "matrix": true, "group": "matrix:python@5" },
            { "value": "3.10", "line": 5, "matrix": true, "group": "matrix:python@5" },
            { "value": "3.12", "line": 14, "matrix": false },
            { "value": "${{ inputs.python }}", "line": 20, "matrix": false }
        ])
    );
    assert!(setup_python_versions("jobs: [\n").is_empty());
    assert!(setup_python_versions("name: x\n").is_empty());

    let java_workflow = "jobs:\n  build:\n    strategy:\n      matrix:\n        java: [17, '21']\n    steps:\n      - uses: actions/setup-java@v4\n        with:\n          java-version: ${{ matrix.java }}\n  other:\n    steps:\n      - uses: actions/setup-java@v4\n        with:\n          java-version: 11\n";
    assert_eq!(
        serde_json::to_value(setup_java_versions(java_workflow)).unwrap(),
        json!([
            { "value": "17", "line": 5, "direct": false, "group": "matrix:java@5" },
            { "value": "21", "line": 5, "direct": false, "group": "matrix:java@5" },
            { "value": "11", "line": 14, "direct": true }
        ])
    );

    let php_workflow = "jobs:\n  build:\n    strategy:\n      matrix:\n        php: ['8.2', '8.3']\n    steps:\n      - uses: shivammathur/setup-php@v2\n        with:\n          php-version: ${{ matrix.php }}\n  other:\n    steps:\n      - uses: shivammathur/setup-php@v2\n        with:\n          php-version: 8.3\n      - uses: shivammathur/setup-php@v2\n        with:\n          php-version: ${{ inputs.php }}\n";
    assert_eq!(
        serde_json::to_value(setup_php_versions(php_workflow)).unwrap(),
        json!([
            { "value": "8.2", "line": 5, "expression": false, "matrix": true },
            { "value": "8.3", "line": 5, "expression": false, "matrix": true },
            { "value": "8.3", "line": 14, "expression": false, "matrix": false },
            { "value": "${{ inputs.php }}", "line": 17, "expression": true, "matrix": false }
        ])
    );

    let ruby_workflow = "jobs:\n  build:\n    strategy:\n      matrix:\n        ruby: ['3.2', '3.3']\n    steps:\n      - uses: ruby/setup-ruby@v1\n        with:\n          ruby-version: ${{ matrix.ruby }}\n  other:\n    steps:\n      - uses: ruby/setup-ruby@v1\n        with:\n          ruby-version: 3.4\n";
    assert_eq!(
        serde_json::to_value(setup_ruby_versions(ruby_workflow)).unwrap(),
        json!([
            { "value": "3.2", "line": 5, "expression": false, "group": "matrix:ruby@5" },
            { "value": "3.3", "line": 5, "expression": false, "group": "matrix:ruby@5" },
            { "value": "3.4", "line": 14, "expression": false }
        ])
    );
}

#[test]
fn align_helpers_rewrite_supported_sources_and_refuse_the_rest() {
    let source_pin = |source: &str, raw: &str, kind: PinKind| pin("file", 1, source, raw, kind);

    assert_eq!(
        align_python(
            &source_pin(".python-version", "3.10.13", PinKind::Pin),
            "3.10.13",
            "3.12"
        ),
        Some("3.12".to_owned())
    );
    assert_eq!(
        align_python(
            &source_pin(".python-version", "python-3.10", PinKind::Pin),
            "python-3.10",
            "3.12"
        ),
        Some("python-3.12".to_owned())
    );
    assert_eq!(
        align_python(
            &source_pin(".python-version", "main", PinKind::Pin),
            "main",
            "3.12"
        ),
        None
    );
    assert_eq!(
        align_python(
            &source_pin(".tool-versions", "3.10.13", PinKind::Pin),
            "python 3.10.13  # pinned",
            "3.12"
        ),
        Some("python 3.12  # pinned".to_owned())
    );
    assert_eq!(
        align_python(
            &source_pin(".tool-versions", "3.10.13", PinKind::Pin),
            "python 3.10.13 3.9",
            "3.12"
        ),
        None
    );
    assert_eq!(
        align_python(
            &source_pin("Dockerfile FROM", "3.11-slim", PinKind::Pin),
            "FROM python:3.11-slim",
            "3.12"
        ),
        Some("FROM python:3.12-slim".to_owned())
    );
    assert_eq!(
        align_python(
            &source_pin("Dockerfile FROM", "3.11-slim", PinKind::Pin),
            "FROM node:20-slim",
            "3.12"
        ),
        None
    );
    assert_eq!(
        align_python(
            &source_pin("setup-python python-version", "3.11", PinKind::Pin),
            "python-version: '3.11'",
            "3.12"
        ),
        Some("python-version: '3.12'".to_owned())
    );

    assert_eq!(
        align_php(
            &source_pin(".php-version", "php-8.2", PinKind::Pin),
            "php-8.2\n",
            "8.3"
        ),
        Some("php-8.3".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin(".php-version", "8.2", PinKind::Pin),
            "8.2\n",
            "8.3"
        ),
        Some("8.3".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin(".php-version", "8.1", PinKind::Pin),
            "8.2\n",
            "8.3"
        ),
        None
    );
    assert_eq!(
        align_php(
            &source_pin(".tool-versions", "8.2", PinKind::Pin),
            "php 8.2 # pinned",
            "8.3"
        ),
        Some("php 8.3 # pinned".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin("composer.json config.platform.php", "8.2", PinKind::Pin),
            "  \"php\": \"8.2\",",
            "8.3"
        ),
        Some("  \"php\": \"8.3\",".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin("Dockerfile FROM", "8.2-fpm", PinKind::Pin),
            "FROM php:8.2-fpm AS build",
            "8.3"
        ),
        Some("FROM php:8.3-fpm AS build".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin("CircleCI image", "8.2", PinKind::Pin),
            "image: cimg/php:8.2@sha256:abc",
            "8.3"
        ),
        None
    );
    assert_eq!(
        align_php(
            &source_pin(
                "GitHub Actions shivammathur/setup-php php-version",
                "8.2",
                PinKind::Pin
            ),
            "php-version: '8.2'",
            "8.3"
        ),
        Some("php-version: '8.3'".to_owned())
    );
    assert_eq!(
        align_php(
            &source_pin("composer.json require.php", "8.2", PinKind::Floor),
            "x",
            "8.3"
        ),
        None
    );
    assert_eq!(
        align_php(
            &source_pin(".php-version", "8.2", PinKind::Pin),
            "8.2\n",
            "8"
        ),
        None
    );

    assert_eq!(
        align_ruby(
            &source_pin(".ruby-version", "ruby-3.3.0", PinKind::Pin),
            "ruby-3.3.0\n",
            "3.4"
        ),
        Some("ruby-3.4".to_owned())
    );
    assert_eq!(
        align_ruby(
            &source_pin(".ruby-version", "3.3.0", PinKind::Pin),
            "3.3.0\n",
            "3.4"
        ),
        Some("3.4".to_owned())
    );
    assert_eq!(
        align_ruby(
            &source_pin(".tool-versions", "3.3.0", PinKind::Pin),
            "ruby 3.3.0 # pinned",
            "3.4"
        ),
        Some("ruby 3.4 # pinned".to_owned())
    );
    assert_eq!(
        align_ruby(
            &source_pin("Gemfile ruby", "3.3.0", PinKind::Pin),
            "ruby \"3.3.0\"",
            "3.4"
        ),
        Some("ruby \"3.4\"".to_owned())
    );
    assert_eq!(
        align_ruby(
            &source_pin("Dockerfile RUN", "3.3.0", PinKind::Pin),
            "RUN rbenv install 3.3.0",
            "3.4"
        ),
        Some("RUN rbenv install 3.4".to_owned())
    );
    assert_eq!(
        align_ruby(
            &source_pin("Gemfile.lock RUBY VERSION", "3.3.0p0", PinKind::Pin),
            "   ruby 3.3.0p0",
            "3.4"
        ),
        None
    );
    assert_eq!(
        align_ruby(
            &source_pin("gemspec required_ruby_version", "3.2", PinKind::Floor),
            "x",
            "3.4"
        ),
        None
    );

    let mut target = released(
        pin(
            "App/App.csproj",
            3,
            "TargetFramework",
            "netcoreapp3.1",
            PinKind::Pin,
        ),
        "netcoreapp3.1",
    );
    assert_eq!(
        align_dotnet(
            &target,
            "    <TargetFramework>netcoreapp3.1</TargetFramework>",
            "8.0"
        ),
        Some("    <TargetFramework>net8.0</TargetFramework>".to_owned())
    );
    target.raw = "netstandard2.0".to_owned();
    assert_eq!(
        align_dotnet(
            &target,
            "    <TargetFramework>netstandard2.0</TargetFramework>",
            "netcoreapp3.1"
        ),
        Some("    <TargetFramework>netcoreapp3.1</TargetFramework>".to_owned())
    );
    target.raw = "net48".to_owned();
    assert_eq!(
        align_dotnet(
            &target,
            "    <TargetFramework>net48</TargetFramework>",
            "8.0"
        ),
        None
    );
}

fn fact_for(purl: &str, version: &str, path: &str, workspace: &str) -> VersionFact {
    VersionFact {
        purl: purl.to_owned(),
        version: version.to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(1.0),
            column: None,
            json_pointer: None,
        },
        workspace: workspace.to_owned(),
        line: None,
        build: None,
    }
}

#[test]
fn facts_helpers_versions_nearest_line_and_incompatibility() {
    assert_eq!(line_of("a\nb\nc\n", "b"), 2.0);
    assert_eq!(line_of("a\nb\nc\n", "missing"), 1.0);
    assert_eq!(line_of("\n\nneedle", "needle"), 3.0);

    let mut line = fact_for("pkg:generic/nodejs", "3.11", ".nvmrc", ".");
    line.line = Some(true);
    assert_eq!(versions_of(&line), ["3.11.0", "3.11.999"]);
    line.line = Some(false);
    assert_eq!(versions_of(&line), ["3.11"]);
    line.version = "1.2.3.4".to_owned();
    line.line = Some(true);
    assert_eq!(versions_of(&line), ["1.2.3.4", "1.2.3.4"]);

    let web = fact_for("pkg:npm/next", "15.0.0", "web/package.json", "web");
    let root = fact_for("pkg:generic/nodejs", "20", ".nvmrc", ".");
    let tools = fact_for("pkg:generic/nodejs", "16", "tools/.nvmrc", "tools");
    let deep = fact_for("pkg:generic/nodejs", "18", "web/deep/.nvmrc", "web/deep");
    let found = nearest(&web, &[root.clone(), tools.clone(), deep.clone()]);
    assert_eq!(found, std::slice::from_ref(&root));
    let self_web = fact_for("pkg:npm/next", "15.0.0", "web/package.json", "web");
    let child = fact_for("pkg:generic/nodejs", "18", "web/.nvmrc", "web");
    assert_eq!(
        nearest(&self_web, &[root.clone(), child.clone(), tools.clone()]),
        std::slice::from_ref(&child)
    );
    let nested = fact_for("pkg:generic/nodejs", "18", "web/deep/.nvmrc", "web/deep");
    assert_eq!(
        nearest(&nested, &[root.clone(), tools.clone(), child.clone()]),
        std::slice::from_ref(&child)
    );
    let orphan = fact_for("pkg:generic/nodejs", "18", "other/.nvmrc", "other");
    assert_eq!(
        nearest(&orphan, &[root.clone(), tools.clone()]),
        std::slice::from_ref(&root)
    );

    let file = RepositoryFile {
        path: "web/package.json".to_owned(),
        workspace: "web".to_owned(),
        contents: "{}".to_owned(),
    };
    let built = fact(
        &file,
        "pkg:npm/next",
        "15.0.0",
        3.0,
        FactExtra {
            build: Some("cu121".to_owned()),
            workspace: Some(".".to_owned()),
            ..FactExtra::default()
        },
    );
    assert_eq!(
        serde_json::to_value(&built).unwrap(),
        json!({
            "purl": "pkg:npm/next",
            "version": "15.0.0",
            "location": { "path": "web/package.json", "line": 3.0 },
            "workspace": ".",
            "build": "cu121"
        })
    );

    let incompatibility = incompatibility(
        IncompatibilityDomain::Javascript,
        &fact_for("pkg:npm/next", "15.0.0", "web/package.json", "web"),
        &fact_for("pkg:generic/nodejs", "16", ".nvmrc", "."),
        "nodejs >= 20",
        &IncompatibilitySource {
            url: "https://example.com/a".to_owned(),
            title: "Example source".to_owned(),
        },
    );
    assert_eq!(
        serde_json::to_value(incompatibility).unwrap(),
        json!({
            "domain": "javascript",
            "subject": {
                "purl": "pkg:npm/next",
                "version": "15.0.0",
                "location": { "path": "web/package.json", "line": 1.0 }
            },
            "requires": {
                "purl": "pkg:generic/nodejs",
                "version": "16",
                "location": { "path": ".nvmrc", "line": 1.0 }
            },
            "constraint": "nodejs >= 20",
            "source": { "url": "https://example.com/a", "title": "Example source" }
        })
    );
}

#[test]
fn facts_include_table_purls_and_collect_repository_statements() {
    let known = table_purls().unwrap();
    assert!(known.contains("pkg:generic/nodejs"));
    assert!(known.contains("pkg:pypi/django"));
    assert!(known.contains("pkg:generic/android/agp"));

    let repo = TempRepo::with_files(
        "facts",
        &[
            (
                "package.json",
                r#"{"dependencies":{"next":"15.0.0"},"devDependencies":{"next":"14.0.0","typescript":"5.4.5"}}"#,
            ),
            (
                "package-lock.json",
                r#"{"lockfileVersion":3,"packages":{"node_modules/react":{"version":"18.2.0"}}}"#,
            ),
            ("requirements.txt", "torch==2.2.0\n"),
            (".nvmrc", "20\n"),
            (
                "ignored/package.json",
                r#"{"dependencies":{"next":"13.0.0"}}"#,
            ),
            (".git/config", "[core]\n"),
        ],
    );
    let ignored = |path: &str| path.starts_with("ignored/");
    let opened = open_repository(repo.path(), &ignored).unwrap();
    let files = opened
        .read(&|name, _| name == "package.json" || name == "package-lock.json")
        .unwrap();
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["package-lock.json", "package.json"]
    );
    let package = files
        .iter()
        .find(|file| file.path == "package.json")
        .unwrap();
    assert_eq!(package.workspace, ".");
    assert!(package.contents.contains("15.0.0"));

    let facts = collect_version_facts(&opened, &ignored).unwrap();
    let next: Vec<&VersionFact> = facts
        .iter()
        .filter(|entry| entry.purl == "pkg:npm/next")
        .collect();
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].version, "15.0.0");
    assert_eq!(next[0].location.line, Some(1.0));
    let torch = facts
        .iter()
        .find(|entry| entry.purl == "pkg:pypi/torch")
        .unwrap();
    assert_eq!(torch.version, "2.2.0");
    let node = facts
        .iter()
        .find(|entry| entry.purl == "pkg:generic/nodejs")
        .unwrap();
    assert_eq!(node.version, "20");
    assert_eq!(node.line, Some(true));
    assert_eq!(facts.len(), 4);
}

#[test]
fn analyze_drift_prod_drift_fixtures() {
    let lambda = TempRepo::fixture("prod-lambda", "tests/fixtures/prod-drift/lambda/repo");
    let report = analyze_drift(lambda.path(), None).unwrap();
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        json!({
            "schemaVersion": "offing.drift.v1",
            "runtimes": [
                {
                    "runtime": "nodejs",
                    "pins": [{
                        "path": "services/billing/.nvmrc",
                        "line": 1,
                        "source": ".nvmrc",
                        "raw": "22",
                        "kind": "pin",
                        "release": "22"
                    }],
                    "releases": ["22"],
                    "floorConflicts": [],
                    "drifted": false
                },
                {
                    "runtime": "python",
                    "pins": [{
                        "path": "services/reports/.python-version",
                        "line": 1,
                        "source": ".python-version",
                        "raw": "3.12",
                        "kind": "pin",
                        "group": ".python-version:services/reports/.python-version",
                        "release": "3.12"
                    }],
                    "releases": ["3.12"],
                    "floorConflicts": [],
                    "drifted": false
                }
            ]
        })
    );
    let node = report
        .runtimes
        .iter()
        .find(|runtime| runtime.runtime == "nodejs")
        .unwrap();
    assert_eq!(node.pins[0].release.as_deref(), Some("22"));
    let python = report
        .runtimes
        .iter()
        .find(|runtime| runtime.runtime == "python")
        .unwrap();
    assert_eq!(python.pins[0].release.as_deref(), Some("3.12"));

    for (label, path) in [
        ("prod-eks", "tests/fixtures/prod-drift/eks/repo"),
        ("prod-k8s", "tests/fixtures/prod-drift/k8s/repo"),
    ] {
        let repo = TempRepo::fixture(label, path);
        let report = analyze_drift(repo.path(), None).unwrap();
        assert!(report.runtimes.is_empty(), "{label}");
    }
}

#[test]
fn heredoc_dash_matches_a_tab_indented_delimiter_only() {
    let repo = TempRepo::with_files(
        "heredoc-dash-tab",
        &[(
            "Dockerfile",
            "FROM alpine:3.22\nRUN <<-EOF\n\tEOF\nFROM golang:1.23\n",
        )],
    );
    assert_eq!(
        serde_json::to_value(collect_go(repo.path()).unwrap()).unwrap(),
        json!([{
            "path": "Dockerfile",
            "line": 4,
            "source": "Dockerfile FROM",
            "raw": "1.23",
            "kind": "pin",
            "release": "1.23"
        }])
    );
}

#[cfg(unix)]
type UnreadableCase = (
    fn(&str) -> CoreResult<Vec<RuntimePin>>,
    &'static [(&'static str, &'static str)],
    &'static str,
    &'static str,
);

#[cfg(unix)]
#[test]
fn collectors_skip_unreadable_files_and_directories_and_keep_the_rest() {
    use std::os::unix::fs::PermissionsExt;

    let cases: [UnreadableCase; 4] = [
        (
            collect_python,
            &[
                (".python-version", "3.12\n"),
                ("locked/.python-version", "3.9\n"),
            ],
            "Dockerfile",
            "FROM python:3.8\n",
        ),
        (
            collect_dotnet,
            &[("global.json", "{ \"sdk\": { \"version\": \"8.0.100\" } }\n")],
            "Dockerfile",
            "FROM mcr.microsoft.com/dotnet/sdk:6.0\n",
        ),
        (
            collect_go,
            &[(".go-version", "1.22\n")],
            "Dockerfile",
            "FROM golang:1.20\n",
        ),
        (
            collect_rust,
            &[("rust-toolchain", "1.75\n")],
            "Dockerfile",
            "FROM rust:1.70\n",
        ),
    ];

    for (collect, files, blocked, blocked_contents) in cases {
        let mut all_files: Vec<(&str, &str)> = files.to_vec();
        all_files.push((blocked, blocked_contents));
        all_files.push(("locked/.keep", ""));
        let repo = TempRepo::with_files("unreadable", &all_files);
        let blocked_path = std::path::Path::new(repo.path()).join(blocked);
        let locked_path = std::path::Path::new(repo.path()).join("locked");
        std::fs::set_permissions(&blocked_path, std::fs::Permissions::from_mode(0o000)).unwrap();
        std::fs::set_permissions(&locked_path, std::fs::Permissions::from_mode(0o000)).unwrap();
        let result = collect(repo.path());
        let privileged = std::fs::read(&blocked_path).is_ok();
        std::fs::set_permissions(&blocked_path, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&locked_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let pins = result.unwrap();
        let paths: std::collections::HashSet<&str> =
            pins.iter().map(|pin| pin.path.as_str()).collect();
        assert!(
            files
                .iter()
                .any(|(path, _)| { !path.starts_with("locked/") && paths.contains(path) }),
            "no readable top-level source was reported"
        );
        if !privileged {
            assert!(!paths.contains(blocked), "{blocked}");
            assert!(
                !paths.iter().any(|path| path.starts_with("locked/")),
                "reported a file below the unreadable directory"
            );
        }
    }
}

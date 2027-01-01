mod package_common;

use offing::port::detectors::python;
use offing::types::DetectorAnalysis;
use package_common::{
    TempRepo, TestBoundary, assert_detector_conformance, assert_deterministic_analysis, context,
    empty_boundary, summary_of, triple, usage_json,
};
use serde_json::{Value, json};
use std::path::Path;

fn python_rules() -> Vec<Value> {
    python::rules::load_rules().unwrap()
}

fn analyze(root: &str, rules: &[Value], boundary: &TestBoundary) -> DetectorAnalysis {
    python::index::analyze_with_rules(&context(root), rules, boundary).unwrap()
}

#[test]
fn python_detector_descriptor_matches_api_shape() {
    let descriptor = python::index::python_detector_new(None).unwrap();
    assert_eq!(
        descriptor
            .get("apiVersion")
            .and_then(serde_json::Value::as_str),
        Some(offing::port::sdk::DETECTOR_API_VERSION)
    );
    assert_eq!(
        descriptor
            .get("version")
            .and_then(serde_json::Value::as_str),
        Some("5")
    );
    assert_eq!(
        descriptor.get("id").and_then(serde_json::Value::as_str),
        Some("python")
    );
    assert_eq!(
        descriptor.get("inputs"),
        Some(&python::index::python_detector_inputs())
    );
}

#[test]
fn python_toml_depth_and_nonfinite_edges() {
    let nested = |depth: usize| {
        python::shared::parse_toml_document(&format!(
            "a = {}1{}\n",
            "[".repeat(depth),
            "]".repeat(depth)
        ))
    };
    assert!(nested(1000).is_some());
    assert!(nested(1001).is_none());
    let overflow = python::shared::parse_toml_document("a = 1e999\nb = -1e999\n").unwrap();
    assert_eq!(overflow, json!({"a": null, "b": null}));
    let dropped = python::toml_parser::parse_toml_with_options(
        "constructor = 1\n[project]\nclassifiers = [\"Programming Language :: Python :: 3.9\"]\n",
        32,
        true,
    )
    .unwrap();
    assert!(dropped.get("constructor").is_none());
    assert!(dropped.get("project").is_some());
    let deep = format!("deep = {}1{}\n", "[".repeat(40), "]".repeat(40));
    assert!(python::toml_parser::parse_toml_with_options(&deep, 32, true).is_none());
}

#[test]
fn python_runtime_declarations_are_reported_with_severity_and_line() {
    let rules = python_rules();
    let cases = [
        (
            ".python-version",
            "3.9.25\n",
            1.0,
            "python.runtime.eol-3.9-and-older",
            "high",
        ),
        (
            "pyproject.toml",
            "[project]\nname = \"app\"\nrequires-python = \">=3.9,<4\"\n",
            3.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
        (
            "setup.cfg",
            "[metadata]\nname = app\n[options]\npython_requires = >=3.9,<4\n",
            4.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
        (
            "setup.cfg",
            "[options]\npython_requires =\n    >=3.9,<4\n",
            3.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
        (
            "setup.py",
            "from setuptools import setup\nsetup(name=\"app\", python_requires=\">=3.9,<4\")\n",
            2.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
        (
            "setup.py",
            "import setuptools\nsetuptools.setup(\n    python_requires=\">=3.9,<4\",\n)\n",
            3.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
        (
            "tox.ini",
            "[tox]\nenvlist = py39\n",
            2.0,
            "python.runtime.eol-3.9-and-older",
            "high",
        ),
        (
            "pyproject.toml",
            "[tool.poetry]\ndescription = \"A modern Python project\"\n\n[tool.poetry.dependencies]\npython = \"^3.9\"\n",
            5.0,
            "python.runtime.eol-3.9-and-older",
            "medium",
        ),
    ];
    for (path, contents, line, rule_id, severity) in cases {
        let repo = TempRepo::with_files("py-runtime", &[(path, contents)]);
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert_eq!(analysis.findings.len(), 1, "{path}: {contents}");
        let finding = &analysis.findings[0];
        assert_eq!(finding.rule_id, rule_id, "{path}");
        assert_eq!(finding.location.path, path);
        assert_eq!(finding.location.line, Some(line), "{path}");
        assert_eq!(
            serde_json::to_value(finding.severity).unwrap(),
            json!(severity),
            "{path}"
        );
        assert!(!finding.sources.is_empty());
    }
}

#[test]
fn python_version_files_and_tox_forms_preserve_exact_lines() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-version-lines",
        &[(
            ".python-version",
            "# Python 3.8 is old\n\n3.17.1\n3.9.25 # legacy\n3.10.14\nsystem\n3\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| (finding.location.line, finding.rule_id.clone()))
            .collect::<Vec<_>>(),
        vec![
            (Some(4.0), "python.runtime.eol-3.9-and-older".to_owned()),
            (Some(5.0), "python.runtime.eol-3.10-and-older".to_owned()),
        ]
    );

    let repo = TempRepo::with_files(
        "py-tox",
        &[(
            "tox.ini",
            "[tox]\nenvlist =\n    py{39,310}-unit, py317\n    lint-py38, docs, pypy39, py3\n[testenv]\nenvlist = py27\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let rows: Vec<(Option<f64>, String)> = analysis
        .findings
        .iter()
        .map(|finding| {
            let summary = summary_of(finding);
            let marker = "includes Python ";
            let start = summary.find(marker).unwrap() + marker.len();
            let version = summary[start..]
                .split(' ')
                .next()
                .unwrap()
                .trim_end_matches('.');
            (finding.location.line, version.to_owned())
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (Some(3.0), "3.9".to_owned()),
            (Some(3.0), "3.10".to_owned()),
            (Some(4.0), "3.8".to_owned()),
        ]
    );

    let repo = TempRepo::with_files(
        "py-tox-env-list",
        &[(
            "tox.ini",
            "[tox]\n# envlist = py27\nenv_list = py39-unit, py39-integration, py317 # py27\n    {env:EXTRA:py38}\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(analysis.findings[0].location.line, Some(3.0));
}

#[test]
fn python_ranges_do_not_guess_unsupported_or_supported_interpreters() {
    let rules = python_rules();
    for range in [
        "<3.9",
        "<=3.9",
        "< 3.9",
        "!= 3.9.*",
        "!=3.9.*",
        "<3.9,!=3.8.*",
        "*",
        ">=3.12",
        ">=3.8,>=3.12",
    ] {
        let repo = TempRepo::with_files(
            "py-range",
            &[
                (
                    "pyproject.toml",
                    &format!("[project]\nrequires-python = \"{range}\"\n"),
                ),
                (
                    "setup.cfg",
                    &format!("[options]\npython_requires = {range}\n"),
                ),
                (
                    "setup.py",
                    &format!("from setuptools import setup\nsetup(python_requires=\"{range}\")\n"),
                ),
            ],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert!(analysis.findings.is_empty(), "{range}");
    }
    for range in ["==3.9.*", "~=3.9.0", ">=3.9, <3.12"] {
        let repo = TempRepo::with_files(
            "py-kept-floor",
            &[(
                "pyproject.toml",
                &format!("[project]\nrequires-python = \"{range}\"\n"),
            )],
        );
        let analysis = analyze(repo.path(), &rules, &empty_boundary());
        assert_eq!(analysis.findings.len(), 1, "{range}");
        assert_eq!(
            analysis.findings[0].rule_id,
            "python.runtime.eol-3.9-and-older"
        );
    }
}

#[test]
fn python_ignores_unrelated_ini_sections_and_dynamic_setup_py() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-ignored",
        &[
            (
                "setup.cfg",
                "# python_requires = >=3.8\n[metadata]\npython_requires = >=3.8\n[options]\npython_requires = >=3.12\n",
            ),
            (
                "setup.py",
                "from setuptools import setup\n# setup(python_requires=\">=3.8\")\ntext = 'setup(python_requires=\">=3.8\")'\nsetup(python_requires=get_version())\nsetup(python_requires=\">=3.8\" + suffix)\nsetup(python_requires=f\">=3.8{suffix}\")\nother(python_requires=\">=3.8\")\n",
            ),
            (
                "tox.ini",
                "[testenv]\nenvlist = py38\n[other]\nenvlist = py39\n",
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
fn python_reports_all_runtime_sources_and_poetry_dependency_lines() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-all-runtime",
        &[
            (".python-version", "3.9.25\n"),
            ("pyproject.toml", "[project]\nrequires-python = \">=3.9\"\n"),
            ("setup.cfg", "[options]\npython_requires = >=3.9\n"),
            ("tox.ini", "[tox]\nenvlist = py39\n"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let mut paths: Vec<String> = analysis
        .findings
        .iter()
        .map(|finding| finding.location.path.clone())
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        vec![".python-version", "pyproject.toml", "setup.cfg", "tox.ini"]
    );

    let repo = TempRepo::with_files(
        "py-poetry-lines",
        &[
            (
                "pyproject.toml",
                "[tool.poetry]\nname = \"django-thing\"\nkeywords = [\"python\", \"django\"]\nclassifiers = [\"Programming Language :: Python :: 3\"]\n[tool.poetry.dependencies]\npython = \"^3.8\"\nDjango = \"^4.2\"\n",
            ),
            (
                "poetry.lock",
                "[[package]]\nname = \"django\"\nversion = \"4.2.11\"\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let lines: std::collections::HashMap<String, Option<f64>> = analysis
        .findings
        .iter()
        .map(|finding| (finding.rule_id.clone(), finding.location.line))
        .collect();
    assert_eq!(
        lines.get("python.runtime.eol-3.9-and-older"),
        Some(&Some(6.0))
    );
    assert_eq!(lines.get("python.package.django-4.2.eol"), Some(&Some(7.0)));
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.location.line.unwrap_or(0.0) >= 6.0)
    );
}

#[test]
fn python_reads_pep621_requirements_poetry_and_lockfiles() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-pep621",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"legacy-app\"\nrequires-python = \">=3.9\"\ndependencies = [\n  \"nose==1.3.7\",\n  \"pycrypto>=2.6.1\",\n]\n\n[project.optional-dependencies]\ntest = [\"django_nose>=1.4\"]\n",
            ),
            (
                "uv.lock",
                "version = 1\n[[package]]\nname = \"nose\"\nversion = \"1.3.7\"\n",
            ),
            (
                "poetry.lock",
                "[[package]]\nname = \"pycrypto\"\nversion = \"2.6.1\"\n",
            ),
            (
                "pdm.lock",
                "[[package]]\nname = \"django-nose\"\nversion = \"1.4.7\"\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let texts: Vec<String> = analysis
        .findings
        .iter()
        .map(|finding| format!("{} {}", finding.rule_id, finding.summary))
        .collect();
    assert_eq!(analysis.findings.len(), 4);
    assert!(texts.iter().any(|text| text.contains("Python 3.9")));
    assert!(texts.iter().any(|text| text.contains("resolved: 1.3.7")));
    assert!(texts.iter().any(|text| text.contains("resolved: 2.6.1")));
    assert!(texts.iter().any(|text| text.contains("resolved: 1.4.7")));

    let repo = TempRepo::with_files(
        "py-requirements",
        &[
            ("requirements.txt", "nose==1.3.7\n"),
            ("requirements-dev.txt", "pycrypto>=2.6\n"),
            (".python-version", "3.8.20\n"),
            (
                "Pipfile.lock",
                "{\"default\":{\"nose\":{\"version\":\"==1.3.7\"}},\"develop\":{\"pycrypto\":{\"version\":\"==2.6.1\"}}}",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 3);
    assert!(
        analysis.findings.iter().any(|finding| {
            serde_json::to_value(finding.severity).unwrap() == json!("critical")
        })
    );
    let runtime = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id.contains("runtime"))
        .unwrap();
    assert_eq!(runtime.location.path, ".python-version");
    assert_eq!(
        serde_json::to_value(runtime.severity).unwrap(),
        json!("high")
    );

    let repo = TempRepo::with_files(
        "py-poetry",
        &[
            (
                "pyproject.toml",
                "[tool.poetry]\nname = \"legacy-app\"\n\n[tool.poetry.dependencies]\npython = \"^3.8\"\ndjango-nose = \"^1.4\"\n\n[tool.poetry.group.dev.dependencies]\nnose = \"1.3.7\"\n",
            ),
            (".tool-versions", "nodejs 22.20.0\npython 3.9.25\n"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 4);
    assert_eq!(
        analysis
            .findings
            .iter()
            .filter(|finding| finding.rule_id.contains("runtime"))
            .count(),
        2
    );
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.location.path == ".tool-versions")
    );
}

#[test]
fn python_supported_projects_and_transitive_locks_are_quiet() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-quiet",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"modern-app\"\nrequires-python = \">=3.11\"\ndependencies = [\"nose2>=0.16\", \"cryptography>=46\"]\n",
            ),
            (
                "requirements.txt",
                "-r requirements-prod.txt\nhttps://example.com/archive.whl\n",
            ),
            (
                "uv.lock",
                "version = 1\n[[package]]\nname = \"nose\"\nversion = \"1.3.7\"\n[[package]]\nname = \"pycrypto\"\nversion = \"2.6.1\"\n",
            ),
        ],
    );
    assert!(
        analyze(repo.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
    let repo = TempRepo::with_files("py-empty", &[("README.md", "No Python project here.\n")]);
    assert!(
        analyze(repo.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
}

#[test]
fn python_narrowest_runtime_rule_and_django_lock_resolution() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-narrow",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"app\"\nrequires-python = \">=3.9\"\n",
            ),
            (".python-version", "3.10.14\n"),
            ("runtime.txt", "python-3.12.1\n"),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let mut rows: Vec<(String, String)> = analysis
        .findings
        .iter()
        .map(|finding| (finding.rule_id.clone(), finding.location.path.clone()))
        .collect();
    rows.sort();
    assert_eq!(
        rows,
        vec![
            (
                "python.runtime.eol-3.10-and-older".into(),
                ".python-version".into()
            ),
            ("python.runtime.eol-3.12".into(), "runtime.txt".into()),
            (
                "python.runtime.eol-3.9-and-older".into(),
                "pyproject.toml".into()
            ),
        ]
    );
    let version = analysis
        .findings
        .iter()
        .find(|finding| finding.location.path == ".python-version")
        .unwrap();
    assert_eq!(version.deadline.as_deref(), Some("2026-10-01"));

    let repo = TempRepo::with_files(
        "py-django-req",
        &[
            ("requirements.txt", "Django==3.2.25\n"),
            ("app.py", "import django\n"),
        ],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "python.package.django-3.2.eol",
        vec![usage_json("app.py", 1.0, "python", "import", "django")],
    )]);
    let analysis = analyze(repo.path(), &rules, &boundary);
    assert_eq!(analysis.findings.len(), 1);
    let finding = &analysis.findings[0];
    assert_eq!(finding.rule_id, "python.package.django-3.2.eol");
    assert_eq!(finding.severity, offing::types::Severity::High);
    assert_eq!(finding.deadline.as_deref(), Some("2024-04-01"));
    assert_eq!(finding.location.path, "requirements.txt");
    assert_eq!(finding.location.line, Some(1.0));
    assert!(finding.summary.contains("resolved: 3.2.25"));
    assert_eq!(
        finding.impact.as_ref().map(|impact| impact.usage_count),
        Some(1.0)
    );

    let pinned = TempRepo::with_files(
        "py-django-pin",
        &[(
            "pyproject.toml",
            "[project]\nname = \"legacy-app\"\ndependencies = [\"Django==4.2.30\"]\n",
        )],
    );
    let analysis = analyze(pinned.path(), &rules, &empty_boundary());
    assert_eq!(
        triple(&analysis.findings[0]),
        (
            "python.package.django-4.2.eol".to_owned(),
            "pyproject.toml".to_owned(),
            3.0
        )
    );

    let locked = TempRepo::with_files(
        "py-django-locked",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"legacy-app\"\ndependencies = [\"Django>=4.1\"]\n",
            ),
            (
                "uv.lock",
                "version = 1\n[[package]]\nname = \"django\"\nversion = \"4.1.13\"\n",
            ),
        ],
    );
    let analysis = analyze(locked.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis.findings[0].rule_id,
        "python.package.django-4.1.eol"
    );
    assert!(summary_of(&analysis.findings[0]).contains("resolved: 4.1.13"));

    let supported = TempRepo::with_files(
        "py-django-supported",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"modern-app\"\ndependencies = [\"Django==5.2.18\"]\n",
            ),
            (
                "uv.lock",
                "version = 1\n[[package]]\nname = \"django\"\nversion = \"6.1.2\"\n",
            ),
        ],
    );
    assert!(
        analyze(supported.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
    let ranged = TempRepo::with_files(
        "py-django-ranged",
        &[
            ("requirements.txt", "Django>=3.2,<4.0\n"),
            ("app.py", "import django\n"),
        ],
    );
    assert!(
        analyze(ranged.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
    let malformed = TempRepo::with_files(
        "py-django-malformed",
        &[(
            "requirements.txt",
            "Django==not-a-version\nrequests==2.31.0\n",
        )],
    );
    assert!(
        analyze(malformed.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
}

#[test]
fn python_optional_groups_and_lock_markers_are_handled() {
    let rules = python_rules();
    let repo = TempRepo::with_files(
        "py-optional",
        &[(
            "pyproject.toml",
            "[project]\nname = \"bfast-like\"\nrequires-python = \">=3.8\"\ndependencies = [\"pydantic>=2.0\"]\n\n[project.optional-dependencies]\ndjango = [\n    \"django>=4.2\",\n    \"django-ninja>=1.0\",\n]\nall = [\n    \"django>=4.2\",\n]\n\n[dependency-groups]\ndev = [\n    \"django>=4.2\",\n]\n",
        )],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| !finding.rule_id.starts_with("python.package.django"))
    );

    let repo = TempRepo::with_files(
        "py-markers",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"bfast-like\"\nrequires-python = \">=3.8\"\n\n[project.optional-dependencies]\ndjango = [\n    \"django>=4.2\",\n]\n",
            ),
            (
                "uv.lock",
                "version = 1\n[[package]]\nname = \"django\"\nversion = \"4.2.30\"\nsource = { registry = \"https://pypi.org/simple\" }\nresolution-markers = [\"python_full_version < '3.10'\"]\n\n[[package]]\nname = \"django\"\nversion = \"5.2.17\"\nsource = { registry = \"https://pypi.org/simple\" }\nresolution-markers = [\"python_full_version >= '3.10'\"]\n",
            ),
        ],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let django: Vec<(String, String, Option<f64>)> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id.starts_with("python.package.django"))
        .map(|finding| {
            (
                finding.rule_id.clone(),
                finding.location.path.clone(),
                finding.location.line,
            )
        })
        .collect();
    assert_eq!(
        django,
        vec![(
            "python.package.django-4.2.eol".to_owned(),
            "pyproject.toml".to_owned(),
            Some(6.0)
        )]
    );
    let django_finding = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "python.package.django-4.2.eol")
        .unwrap();
    assert!(summary_of(django_finding).contains("resolved: 4.2.30, 5.2.17"));
}

#[test]
fn python_scheduled_line_predicate() {
    use python::index::stays_on_scheduled_line_value as stays;
    assert!(stays("pinned runtime", "3.11.4", (3, 11)));
    assert!(stays("pinned runtime", "python-3.11", (3, 11)));
    assert!(stays("compatibility range", ">=3.11,<3.12", (3, 11)));
    assert!(stays("compatibility range", "==3.11.*", (3, 11)));
    assert!(!stays("compatibility range", ">=3.11", (3, 11)));
    assert!(!stays("compatibility range", "~=3.11", (3, 11)));
    assert!(!stays("compatibility range", ">=3.9,<3.12", (3, 11)));
    assert!(!stays("pinned runtime", "3.12", (3, 11)));
    assert!(!stays("pinned runtime", "3.10", (3, 11)));
}

#[test]
fn python_pep723_scripts_find_runtime_and_package_dependencies() {
    let rules = python_rules();
    let script = "# /// script\n# requires-python = \">=3.8\"\n# dependencies = [\n#   \"sklearn==0.0\",\n#   \"rich\",\n# ]\n# ///\nprint(\"sklearn==0.0\")\n";
    let repo = TempRepo::with_files("py-script", &[("tool.py", script)]);
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    let mut rows: Vec<(String, f64)> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id.starts_with("python."))
        .map(|finding| {
            (
                finding.location.path.clone(),
                finding.location.line.unwrap_or(0.0),
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.total_cmp(&right.1))
    });
    assert_eq!(
        rows,
        vec![("tool.py".to_owned(), 2.0), ("tool.py".to_owned(), 4.0)]
    );
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.rule_id == "python.runtime.eol-3.9-and-older")
    );
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.rule_id == "python.package.sklearn.deprecated")
    );

    let repo = TempRepo::with_files(
        "py-script-bad",
        &[("bad.py", "# /// script\n# not toml [\n# ///\n")],
    );
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "script");
    assert_eq!(analysis.unclassified[0].reason, "the metadata is not TOML");
    assert_eq!(analysis.unclassified[0].location.line, Some(2.0));
}

#[test]
fn python_notebook_fixtures_satisfy_detector_conformance() {
    let rules = python_rules();
    for (label, path) in [
        ("jupyter", "tests/fixtures/notebooks/jupyter"),
        ("colab", "tests/fixtures/notebooks/colab"),
        ("kaggle", "tests/fixtures/notebooks/kaggle"),
    ] {
        let repo = TempRepo::fixture(&format!("python-conformance-{label}"), path);
        let first = analyze(repo.path(), &rules, &empty_boundary());
        let second = analyze(repo.path(), &rules, &empty_boundary());
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }
}

#[test]
fn python_notebook_fixtures_report_magics_and_kernel() {
    let rules = python_rules();
    let line_of = |path: &Path, needle: &str| -> f64 {
        let text = std::fs::read_to_string(path).unwrap();
        (text
            .split('\n')
            .position(|line| line.contains(needle))
            .unwrap()
            + 1) as f64
    };
    let jupyter = TempRepo::fixture("py-jupyter", "tests/fixtures/notebooks/jupyter");
    let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/notebooks/jupyter/analysis.ipynb");
    let analysis = analyze(jupyter.path(), &rules, &empty_boundary());
    let django = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "python.package.django-3.2.eol")
        .unwrap();
    assert_eq!(
        django.location.line,
        Some(line_of(&fixture_path, "%pip install"))
    );
    assert_eq!(
        django.location.json_pointer.as_deref(),
        Some("/cells/1/source/0")
    );
    assert!(django.summary.contains("Notebook cell 2, line 1."));
    let pycrypto = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id == "python.package.pycrypto.obsolete")
        .unwrap();
    assert_eq!(
        pycrypto.location.line,
        Some(line_of(&fixture_path, "%conda install"))
    );
    assert_eq!(
        pycrypto.location.json_pointer.as_deref(),
        Some("/cells/3/source/0")
    );
    let runtime = analysis
        .findings
        .iter()
        .find(|finding| finding.rule_id.contains("runtime"))
        .unwrap();
    assert_eq!(
        runtime.location.line,
        Some(line_of(&fixture_path, "\"version\": \"3.8.10\""))
    );
    assert_eq!(
        runtime.location.json_pointer.as_deref(),
        Some("/metadata/language_info/version")
    );
    assert_eq!(
        serde_json::to_value(runtime.severity).unwrap(),
        json!("medium")
    );

    let colab = TempRepo::fixture("py-colab", "tests/fixtures/notebooks/colab");
    let analysis = analyze(colab.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(
        analysis.findings[0].rule_id,
        "python.package.sklearn.deprecated"
    );
    assert_eq!(
        analysis.findings[0].location.json_pointer.as_deref(),
        Some("/cells/0/source/0")
    );

    let kaggle = TempRepo::fixture("py-kaggle", "tests/fixtures/notebooks/kaggle");
    let analysis = analyze(kaggle.path(), &rules, &empty_boundary());
    let packages: Vec<&str> = analysis
        .findings
        .iter()
        .filter(|finding| finding.rule_id.starts_with("python.package."))
        .map(|finding| finding.rule_id.as_str())
        .collect();
    assert_eq!(packages, vec!["python.package.nose.maintenance-only"]);
}

#[test]
fn python_untrusted_notebooks_are_reported_not_thrown() {
    assert!(python::parse_notebook::parse_notebook("{").is_none());
    assert!(
        python::parse_notebook::parse_notebook(&format!(
            "{}{}",
            "[".repeat(100_000),
            "]".repeat(100_000)
        ))
        .is_none()
    );
    assert!(python::parse_notebook::parse_notebook("{\"cells\": {}}").is_none());
    let parsed = python::parse_notebook::parse_notebook(
        "{\"cells\": [{\"cell_type\": \"code\", \"source\": \"%pip install nose\"}]}",
    )
    .unwrap();
    assert_eq!(parsed.packages.len(), 1);
    let single = python::parse_notebook::parse_notebook(
        "{\"cells\": [{\"cell_type\": \"code\", \"source\": \"x = 1\\n\\n%pip install nose\\n\"}]}",
    )
    .unwrap();
    assert_eq!(single.packages[0].source.notebook.cell_line, Some(3.0));

    let repo = TempRepo::with_files(
        "py-bad-notebooks",
        &[
            ("broken.ipynb", "not json"),
            ("large.ipynb", &" ".repeat(10 * 1024 * 1024 + 1)),
        ],
    );
    let rules = python_rules();
    let analysis = analyze(repo.path(), &rules, &empty_boundary());
    assert!(analysis.findings.is_empty());
    let mut refs: Vec<&str> = analysis
        .unclassified
        .iter()
        .map(|reference| reference.reference.as_str())
        .collect();
    refs.sort();
    assert_eq!(refs, vec!["broken.ipynb", "large.ipynb"]);
}

#[test]
fn python_notebook_surrogate_escapes_preserve_later_pairs() {
    let parsed = python::parse_notebook::parse_notebook(
        r#"{"nbformat":4,"metadata":{},"cells":[{"cell_type":"code","source":["x = \ud800\udbff\udfff\n"]}]}"#,
    )
    .unwrap();
    assert_eq!(parsed.code[0].text, "x = \u{FFFD}\u{10FFFF}");
}

#[test]
fn python_notebook_usage_boundary_maps_cell_lines() {
    use offing::types::SourceUsageContract;
    use python::notebooks::{NotebookScan, notebook_usages};
    use python::parse_notebook::{Notebook, parse_notebook};
    use python::types::ProjectScan;
    let parsed = parse_notebook(
        "{\"cells\": [{\"cell_type\": \"code\", \"source\": [\"import nose\\n\", \"nose.run()\\n\"], \"metadata\": {}}], \"metadata\": {}}",
    )
    .unwrap();
    assert_eq!(parsed.code.len(), 2);
    let notebook = NotebookScan {
        project: ProjectScan::new("nb.ipynb"),
        code: parsed.code.clone(),
    };
    let contracts = vec![SourceUsageContract {
        id: "python.package.nose.maintenance-only".to_owned(),
        matchers: Vec::new(),
    }];
    let mut python_map = std::collections::HashMap::new();
    python_map.insert(
        "nb.ipynb".to_owned(),
        json!({
            "python.package.nose.maintenance-only": [
                usage_json("nb.ipynb", 1.0, "python", "import", "nose")
            ]
        }),
    );
    let boundary = TestBoundary {
        python: python_map,
        ..TestBoundary::new()
    };
    let found = notebook_usages(&[notebook], &contracts, &boundary).unwrap();
    let usages = &found["python.package.nose.maintenance-only"];
    assert_eq!(usages.len(), 1);
    assert_eq!(usages[0].location.path, "nb.ipynb");
    assert_eq!(usages[0].location.line, Some(1.0));
    assert_eq!(
        usages[0].location.json_pointer.as_deref(),
        Some("/cells/0/source/0")
    );
    let _: Option<Notebook> = None;
}

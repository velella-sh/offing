use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::source_usage::{
    SourceUsageOptions, analyze_source_usage, analyze_source_usage_with_options,
};
use offing::port::upgrade::python_stdlib::analyze_with as analyze_stdlib_with;
use offing::port::usage::javascript::analyze_javascript_file;
use offing::port::usage::python::analyze_python_source;
use offing::port::usage::tree_sitter::MAXIMUM_PARSE_BYTES;
use offing::types::{
    SourceLanguage, SourceUsage, SourceUsageAnalysis, SourceUsageContract, SourceUsageKind,
    UsageMatcher,
};
use velella_ebb::types::domain::SymbolShape;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Repo {
    root: PathBuf,
}

impl Repo {
    fn new(files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-usage-lang-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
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

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn contract(id: &str, matchers: Vec<UsageMatcher>) -> SourceUsageContract {
    SourceUsageContract {
        id: id.into(),
        matchers,
    }
}

fn import(language: SourceLanguage, module: &str) -> UsageMatcher {
    UsageMatcher::Import {
        language,
        module: module.into(),
    }
}

fn call(language: SourceLanguage, module: &str, targets: &[&str]) -> UsageMatcher {
    UsageMatcher::Call {
        language,
        module: module.into(),
        targets: targets.iter().map(|target| (*target).to_owned()).collect(),
    }
}

fn analyses(root: &str, contracts: &[SourceUsageContract]) -> Vec<SourceUsageAnalysis> {
    analyze_source_usage(root, contracts, None).unwrap()
}

fn describe(usages: &[SourceUsage]) -> Vec<String> {
    usages
        .iter()
        .map(|usage| {
            format!(
                "{} {}:{}:{} {}",
                match usage.kind {
                    SourceUsageKind::Import => "import",
                    SourceUsageKind::Call => "call",
                    SourceUsageKind::ConfigKey => "config-key",
                    SourceUsageKind::Symbol => "symbol",
                },
                usage.location.path,
                usage.location.line.unwrap_or(0.0) as i64,
                usage.location.column.unwrap_or(0.0) as i64,
                usage.symbol
            )
        })
        .collect()
}

fn js_contract(language: SourceLanguage) -> SourceUsageContract {
    contract(
        "request",
        vec![
            import(language, "request"),
            call(language, "request", &["default", "get", "post", "Client"]),
        ],
    )
}

#[test]
fn javascript_jsx_tsx_and_syntax_errors_are_parsed() {
    let files = [
        (
            "view.jsx",
            "import request from \"request\";\nexport const View = () => <div onClick={() => request.get(url)} />;\n",
        ),
        (
            "view.tsx",
            "import request from \"request\";\nexport const View = (): JSX.Element => <div onClick={() => request.post(url as string)} />;\n",
        ),
        (
            "broken.js",
            "import request from \"request\";\nrequest.get(url);\nfunction (( {\n",
        ),
    ];
    let mut calls = Vec::new();
    for (path, source) in files {
        let language = if path.ends_with(".jsx") || path.ends_with(".tsx") {
            SourceLanguage::Typescript
        } else {
            SourceLanguage::Javascript
        };
        let parsed = analyze_javascript_file(path, language, source, &[js_contract(language)])
            .unwrap()
            .unwrap();
        calls.extend(
            parsed
                .by_contract
                .get("request")
                .unwrap()
                .iter()
                .filter(|usage| usage.kind == SourceUsageKind::Call)
                .map(|usage| {
                    format!(
                        "call {}:{}:{} {}",
                        path,
                        usage.location.line.unwrap() as i64,
                        usage.location.column.unwrap() as i64,
                        usage.symbol
                    )
                }),
        );
    }
    calls.sort();
    assert_eq!(
        calls,
        vec![
            "call broken.js:2:1 request.get",
            "call view.jsx:2:47 request.get",
            "call view.tsx:2:60 request.post",
        ]
    );
}

#[test]
fn javascript_alias_density_is_capped_and_ordinary_files_are_not() {
    fn exploding(layers: usize, width: usize) -> String {
        let mut lines = vec!["import e from \"request\";".to_owned()];
        let mut previous = "e".to_owned();
        for layer in 0..layers {
            let prefix = format!("n{layer}_");
            for index in 0..width {
                let head = if layer == 0 {
                    previous.clone()
                } else {
                    format!("{previous}{}", index % width)
                };
                lines.push(format!("const {prefix}{index} = {head};"));
            }
            previous = prefix;
        }
        format!("{}\n", lines.join("\n"))
    }
    let source = exploding(4, 2_500);
    let parsed = analyze_javascript_file(
        "explode.js",
        SourceLanguage::Javascript,
        &source,
        &[js_contract(SourceLanguage::Javascript)],
    )
    .unwrap()
    .unwrap();
    assert!(parsed.analysis_capped);

    let repo = Repo::new(&[("explode.js", &source)]);
    let mut skips = Vec::new();
    let mut options = SourceUsageOptions {
        parser: true,
        file_system: None,
        skips: Some(&mut skips),
        memory_statistics: None,
    };
    analyze_source_usage_with_options(
        repo.path(),
        &[js_contract(SourceLanguage::Javascript)],
        &mut options,
    )
    .unwrap();
    assert!(
        skips
            .iter()
            .any(|skip| skip.starts_with("explode.js:") && skip.contains("capped")),
        "{skips:?}"
    );

    let mut lines = vec!["import request from \"request\";".to_owned()];
    for index in 0..400 {
        lines.push(format!("const a{index} = opts.v{index};"));
    }
    lines.push("request.get(\"u\");".to_owned());
    let ordinary = format!("{}\n", lines.join("\n"));
    let parsed = analyze_javascript_file(
        "ordinary.js",
        SourceLanguage::Javascript,
        &ordinary,
        &[js_contract(SourceLanguage::Javascript)],
    )
    .unwrap()
    .unwrap();
    assert!(!parsed.analysis_capped);
    assert_eq!(
        describe(parsed.by_contract.get("request").unwrap()),
        vec![
            "import ordinary.js:1:22 request",
            "call ordinary.js:402:1 request.get",
        ]
    );
}

#[test]
fn javascript_oversized_files_fall_back_and_lookalikes_are_ignored() {
    let oversized = format!("// {}\n", "x".repeat(MAXIMUM_PARSE_BYTES));
    let parsed = analyze_javascript_file(
        "big.js",
        SourceLanguage::Javascript,
        &oversized,
        &[js_contract(SourceLanguage::Javascript)],
    )
    .unwrap();
    assert!(parsed.is_none());

    let lookalike = Repo::new(&[(
        "lookalike.ts",
        "import other from \"requests\";\nimport request from \"request-promise\";\nother.get(url);\nrequest.get(url);\nconst holder = { request: () => 1 };\nholder.request();\nconst get = () => 1;\nget();\n/* import request from \"request\" */\nconst text = `request.get()`;\n",
    )]);
    assert!(
        analyses(lookalike.path(), &[js_contract(SourceLanguage::Typescript)])[0]
            .usages
            .is_empty()
    );
}

#[test]
fn python_stdlib_upgrade_caller_uses_this_source_usage_boundary() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/upgrade/python-stdlib");
    let root = serde_json::json!(fixture.to_string_lossy());
    let issues = analyze_stdlib_with(
        &root,
        &serde_json::json!({"version": "3.13"}),
        &|root, contracts| analyze_source_usage(root, contracts, None),
    )
    .unwrap();
    let summary: Vec<(String, String, i64, String)> = issues
        .iter()
        .map(|issue| {
            (
                issue["level"].as_str().unwrap().to_owned(),
                issue["subject"].as_str().unwrap().to_owned(),
                issue["line"].as_f64().unwrap() as i64,
                issue["evidence"]["value"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "warning".to_owned(),
                "datetime.datetime.utcnow".to_owned(),
                13,
                "python.symbol.datetime.utcnow".to_owned()
            ),
            (
                "blocker".to_owned(),
                "cgi".to_owned(),
                3,
                "python.module.cgi.removed".to_owned()
            ),
            (
                "blocker".to_owned(),
                "telnetlib".to_owned(),
                4,
                "python.module.telnetlib.removed".to_owned()
            ),
            (
                "blocker".to_owned(),
                "lib2to3".to_owned(),
                17,
                "python.module.lib2to3.removed".to_owned()
            ),
        ]
    );
}

#[test]
fn python_imports_aliases_multiline_and_lookalikes_match_the_baseline() {
    let contract = contract(
        "requests",
        vec![
            import(SourceLanguage::Python, "requests"),
            call(
                SourceLanguage::Python,
                "requests",
                &["default", "get", "post", "Session", "adapters.HTTPAdapter"],
            ),
        ],
    );
    let repo = Repo::new(&[
        (
            "imports.py",
            "import os, requests\nimport requests.adapters as adapters\nfrom requests import *\nfrom requests.adapters import (\n    HTTPAdapter,\n)\nfrom . import requests\n",
        ),
        (
            "alias.py",
            "import requests\nget = requests.get\nsession = requests\nfetch = session.get\nget(url)\nsession.post(url)\nfetch(url)\nsession(options)\n",
        ),
        (
            "multiline.py",
            "def handler():\n    import requests\n    return requests.get(\n        \"https://example.com\",\n    )\n\nclient = (requests\n    .Session())\n",
        ),
        (
            "lookalike.py",
            "import requests_toolbelt\nfrom other import requests\nrequests_toolbelt.get(url)\nrequests.get(url)\nholder = {\"requests\": lambda: 1}\nholder[\"requests\"]()\nget = lambda: 1\nget()\n# import requests\ntext = \"\"\"requests.get()\"\"\"\n",
        ),
    ]);
    let result = analyses(repo.path(), &[contract]);
    let usages = &result[0].usages;
    let in_file = |path: &str| -> Vec<String> {
        describe(
            &usages
                .iter()
                .filter(|usage| usage.location.path == path)
                .cloned()
                .collect::<Vec<_>>(),
        )
    };
    let import_lines: Vec<i64> = usages
        .iter()
        .filter(|usage| {
            usage.kind == SourceUsageKind::Import && usage.location.path == "imports.py"
        })
        .map(|usage| usage.location.line.unwrap() as i64)
        .collect();
    assert_eq!(import_lines, vec![1, 2, 3, 4]);
    assert_eq!(
        in_file("alias.py"),
        vec![
            "import alias.py:1:8 requests",
            "call alias.py:5:1 requests.get",
            "call alias.py:6:1 requests.post",
            "call alias.py:7:1 requests.get",
            "call alias.py:8:1 requests",
        ]
    );
    assert_eq!(
        in_file("multiline.py"),
        vec![
            "import multiline.py:2:12 requests",
            "call multiline.py:3:12 requests.get",
            "call multiline.py:7:11 requests.Session",
        ]
    );
    assert!(in_file("lookalike.py").is_empty());
}

#[test]
fn python_symbol_matchers_handle_methods_references_and_options() {
    let contracts = vec![contract(
        "r",
        vec![UsageMatcher::Symbol {
            language: SourceLanguage::Python,
            module: None,
            symbol: "assertEquals".into(),
            shape: SymbolShape::Method,
            option: None,
            argument: None,
            replacement: None,
        }],
    )];
    let source = "import unittest\nfrom typing import Generic\nclass A(Generic[T]):\n    def t(self):\n        self.assertEquals(1, 1)\nclass B(unittest.TestCase):\n    def t(self):\n        self.assertEquals(1, 1)\nclass C(unittest.Foo):\n    def t(self):\n        self.assertEquals(1, 1)\nclass D(make().TestCase):\n    def t(self):\n        self.assertEquals(1, 1)\n";
    let parsed = analyze_python_source("x.py", source, &contracts)
        .unwrap()
        .unwrap();
    assert_eq!(
        describe(parsed.by_contract.get("r").unwrap()),
        vec!["symbol x.py:8:14 assertEquals"]
    );

    let refs = vec![contract(
        "r",
        vec![UsageMatcher::Symbol {
            language: SourceLanguage::Python,
            module: Some("ast".into()),
            symbol: "Num".into(),
            shape: SymbolShape::Reference,
            option: None,
            argument: None,
            replacement: None,
        }],
    )];
    let parsed = analyze_python_source("x.py", "import ast\nisinstance(n, ast.Num)\n", &refs)
        .unwrap()
        .unwrap();
    assert_eq!(
        describe(parsed.by_contract.get("r").unwrap()),
        vec!["symbol x.py:2:15 ast.Num"]
    );
}

#[test]
fn utf8_bom_counts_as_javascript_whitespace_on_first_lines() {
    let repo = Repo::new(&[
        (
            "A.cs",
            "\u{feff}using Acme.Storage;\nclass A { void M() { var a = Account.Parse(\"x\"); } }\n",
        ),
        ("settings.yaml", "\u{feff}engine: 18\n"),
    ]);
    let csharp = contract(
        "c",
        vec![
            import(SourceLanguage::Csharp, "Acme.Storage"),
            call(SourceLanguage::Csharp, "Acme.Storage", &["Account.Parse"]),
        ],
    );
    let config = contract(
        "cfg",
        vec![UsageMatcher::ConfigKey {
            language: SourceLanguage::Yaml,
            key: "engine".into(),
            value_includes: None,
        }],
    );
    let result = analyses(repo.path(), &[csharp, config]);
    assert_eq!(
        describe(&result[0].usages),
        vec![
            "import A.cs:1:2 Acme.Storage",
            "call A.cs:2:30 Acme.Storage.Account.Parse",
        ]
    );
    assert_eq!(
        describe(&result[1].usages),
        vec!["config-key settings.yaml:1:2 engine"]
    );
}

#[test]
fn csharp_using_aliases_namespace_calls_and_verbatim_strings() {
    let matchers = vec![
        import(SourceLanguage::Csharp, "Acme.Storage"),
        call(
            SourceLanguage::Csharp,
            "Acme.Storage",
            &["Account.Parse", "Account"],
        ),
        call(SourceLanguage::Csharp, "Acme.Storage.Blob", &["BlobClient"]),
    ];
    let repo = Repo::new(&[(
        "A.cs",
        "using Acme.Storage;\n\nclass A { void M() { var a = Account.Parse(\"x\"); var b = new Account(); var c = Acme.Storage.Account.Parse(\"y\"); } }\n",
    )]);
    assert_eq!(
        describe(&analyses(repo.path(), &[contract("c", matchers.clone())])[0].usages),
        vec![
            "import A.cs:1:1 Acme.Storage",
            "call A.cs:3:30 Acme.Storage.Account.Parse",
            "call A.cs:3:62 Acme.Storage.Account",
            "call A.cs:3:81 Acme.Storage.Account.Parse",
        ]
    );

    let repo = Repo::new(&[(
        "A.cs",
        "global using Acme.Storage.Blob;\nusing static Acme.Storage.Account;\nusing S = Acme.Storage;\nclass A { void M() { S.Account.Parse(\"x\"); BlobClient(); Parse(); } }\n",
    )]);
    assert_eq!(
        describe(&analyses(repo.path(), &[contract("c", matchers.clone())])[0].usages),
        vec![
            "import A.cs:1:1 Acme.Storage",
            "import A.cs:2:1 Acme.Storage",
            "import A.cs:3:1 Acme.Storage",
            "call A.cs:4:22 Acme.Storage.Account.Parse",
            "call A.cs:4:44 Acme.Storage.Blob.BlobClient",
        ]
    );

    let repo = Repo::new(&[(
        "A.cs",
        "using Acme.Storage;\nclass A { void M() { var p = @\"C:\\dir\\\"; var a = Account.Parse(p); } }\n",
    )]);
    assert_eq!(
        describe(&analyses(repo.path(), &[contract("c", matchers.clone())])[0].usages),
        vec![
            "import A.cs:1:1 Acme.Storage",
            "call A.cs:2:50 Acme.Storage.Account.Parse",
        ]
    );

    let repo = Repo::new(&[(
        "A.cs",
        "using Acme.Storage;\nclass A { void M() {\n  var s = $@\"say \"\"Account.Parse(x)\"\" and\nAccount.Parse(y) still text\";\n  var a = Account.Parse(s);\n} }\n",
    )]);
    assert_eq!(
        describe(&analyses(repo.path(), &[contract("c", matchers)])[0].usages),
        vec![
            "import A.cs:1:1 Acme.Storage",
            "call A.cs:5:11 Acme.Storage.Account.Parse",
        ]
    );
}

#[test]
fn language_imports_ignore_comments_and_other_languages() {
    let repo = Repo::new(&[
        (
            "src/main/java/App.java",
            "package app;\n\nimport com.mysql.jdbc.Driver;\nimport static com.mysql.cj.util.StringUtils.isNullOrEmpty;\nimport com.mysql.cj.jdbc.*;\nimport java.util.List;\nimport com.mysqlx.Other;\n\nclass App {}\n",
        ),
        (
            "src/App.kt",
            "package app\n\nimport com.mysql.cj.jdbc.Driver as MySql\nimport com.mysql.jdbc.*\nimport kotlin.io.println\n",
        ),
        (
            "A.java",
            "// import com.mysql.jdbc.Driver;\n/* import com.mysql.jdbc.Driver;\nimport com.mysql.jdbc.Driver; */\nclass A { String s = \"import com.mysql.jdbc.Driver;\"; }\n",
        ),
        ("B.kt", "val text = \"import com.mysql.jdbc.Driver\"\n"),
        ("notes.txt", "import com.mysql.jdbc.Driver;\n"),
    ]);
    let java = contract(
        "driver",
        vec![
            import(SourceLanguage::Java, "com.mysql"),
            import(SourceLanguage::Kotlin, "com.mysql"),
        ],
    );
    let result = analyses(repo.path(), &[java]);
    assert_eq!(
        describe(&result[0].usages),
        vec![
            "import src/App.kt:3:8 com.mysql",
            "import src/App.kt:4:8 com.mysql",
            "import src/main/java/App.java:3:8 com.mysql",
            "import src/main/java/App.java:4:15 com.mysql",
            "import src/main/java/App.java:5:8 com.mysql",
        ]
    );

    let java_only = contract("j", vec![import(SourceLanguage::Java, "com.mysql")]);
    assert!(
        analyses(repo.path(), &[java_only])[0]
            .usages
            .iter()
            .all(|usage| usage.location.path == "src/main/java/App.java")
    );
    let kotlin_only = contract("k", vec![import(SourceLanguage::Kotlin, "com.mysql")]);
    assert!(
        analyses(repo.path(), &[kotlin_only])[0]
            .usages
            .iter()
            .all(|usage| usage.location.path == "src/App.kt")
    );
}

#[test]
fn php_and_ruby_alias_caps_and_cycles_finish_without_throwing() {
    let contract_php = contract(
        "Swift_Mailer",
        vec![
            import(SourceLanguage::Php, "Swift_Mailer"),
            call(
                SourceLanguage::Php,
                "Swift_Mailer",
                &["Swift_Mailer::newInstance"],
            ),
        ],
    );
    let chain = {
        let mut lines = vec!["use Swift_Mailer as A0;".to_owned()];
        for index in 0..12 {
            lines.push(format!("use A{index} as A{};", index + 1));
        }
        lines.push("A1::newInstance($transport);".to_owned());
        lines.join("\n")
    };
    let repo = Repo::new(&[
        (
            "lib/cycle.php",
            "use A as B;\nuse B as A;\nB::newInstance($transport);\n",
        ),
        ("lib/chain.php", &chain),
    ]);
    let result = analyses(repo.path(), &[contract_php]);
    assert_eq!(
        describe(
            &result[0]
                .usages
                .iter()
                .filter(|usage| usage.kind == SourceUsageKind::Call)
                .cloned()
                .collect::<Vec<_>>()
        ),
        vec!["call lib/chain.php:14:1 Swift_Mailer.Swift_Mailer::newInstance"]
    );

    let mut receivers = Vec::new();
    for index in 0..70 {
        receivers.push(format!("use Swift_Mailer as M{index};"));
    }
    receivers.push("M0::newInstance($transport);".into());
    receivers.push("M69::newInstance($transport);".into());
    let receiver_file = receivers.join("\n");
    let mut aliases = Vec::new();
    for index in 0..300 {
        aliases.push(format!("use Swift_Mailer as N{index};"));
    }
    aliases.push("N0::newInstance($transport);".into());
    aliases.push("N299::newInstance($transport);".into());
    let alias_file = aliases.join("\n");
    let repo = Repo::new(&[
        ("lib/receivers.php", &receiver_file),
        ("lib/aliases.php", &alias_file),
    ]);
    let result = analyses(repo.path(), &[js_php_contract()]);
    let calls: Vec<String> = result[0]
        .usages
        .iter()
        .filter(|usage| usage.kind == SourceUsageKind::Call)
        .map(|usage| {
            format!(
                "{}:{}",
                usage.location.path,
                usage.location.line.unwrap() as i64
            )
        })
        .collect();
    assert_eq!(calls, vec!["lib/aliases.php:301", "lib/receivers.php:71"]);
    assert_eq!(
        result[0]
            .usages
            .iter()
            .filter(|usage| usage.usage_kind_is_import() && usage.location.path == "lib/aliases.php")
            .count(),
        256
    );
    assert_eq!(
        result[0]
            .usages
            .iter()
            .filter(
                |usage| usage.usage_kind_is_import() && usage.location.path == "lib/receivers.php"
            )
            .count(),
        70
    );

    let ruby_contract = contract(
        "json",
        vec![
            import(SourceLanguage::Ruby, "json"),
            call(SourceLanguage::Ruby, "json", &["JSON.parse"]),
        ],
    );
    let many_aliases = format!(
        "{}\nA1.parse(x)\n",
        (0..30_000)
            .map(|index| format!("A{index} = JSON"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let cycle = "A = B\nB = A\n";
    let repo = Repo::new(&[("lib/aliases.rb", &many_aliases), ("lib/cycle.rb", cycle)]);
    let result = analyses(repo.path(), &[ruby_contract]);
    assert!(result[0].usages.iter().any(|usage| {
        usage.kind == SourceUsageKind::Call && usage.location.line == Some(30_001.0)
    }));
}

fn js_php_contract() -> SourceUsageContract {
    contract(
        "Swift_Mailer",
        vec![
            import(SourceLanguage::Php, "Swift_Mailer"),
            call(
                SourceLanguage::Php,
                "Swift_Mailer",
                &["Swift_Mailer::newInstance"],
            ),
        ],
    )
}

trait UsageKindExt {
    fn usage_kind_is_import(&self) -> bool;
}

impl UsageKindExt for SourceUsage {
    fn usage_kind_is_import(&self) -> bool {
        self.kind == SourceUsageKind::Import
    }
}

#[test]
fn dart_deferred_prefixes_and_swift_aliases_and_dynamic_lookups() {
    let dart_contract = contract(
        "example",
        vec![
            import(SourceLanguage::Dart, "example_widgets"),
            call(
                SourceLanguage::Dart,
                "example_widgets",
                &["fetch", "Client"],
            ),
        ],
    );
    let repo = Repo::new(&[
        (
            "lib/main.dart",
            "import 'package:example_widgets/example_widgets.dart'\n    deferred as ew;\nvoid main() { ew.fetch(url); }\n",
        ),
        (
            "lib/html.dart",
            "import 'dart:html' as html;\nvoid main() { html.window.alert('x'); }\n",
        ),
        (
            "lib/plain.dart",
            "import 'package:example_widgets/example_widgets.dart';\nvoid main() { fetch(url); }\n",
        ),
    ]);
    let html_contract = contract(
        "html",
        vec![
            import(SourceLanguage::Dart, "dart:html"),
            call(SourceLanguage::Dart, "dart:html", &["window.alert"]),
        ],
    );
    let result = analyses(repo.path(), &[dart_contract, html_contract]);
    assert_eq!(
        describe(&result[0].usages),
        vec![
            "import lib/main.dart:1:1 example_widgets",
            "call lib/main.dart:3:15 example_widgets.fetch",
            "import lib/plain.dart:1:1 example_widgets",
        ]
    );
    assert_eq!(
        describe(&result[1].usages),
        vec![
            "import lib/html.dart:1:1 dart:html",
            "call lib/html.dart:2:15 dart:html.window.alert",
        ]
    );

    let swift_contract = contract(
        "ExampleLibrary",
        vec![
            import(SourceLanguage::Swift, "ExampleLibrary"),
            call(SourceLanguage::Swift, "ExampleLibrary", &["Client.request"]),
        ],
    );
    let repo = Repo::new(&[(
        "Sources/App.swift",
        "@testable import ExampleLibrary\ntypealias LegacyClient = ExampleLibrary.Client\nExampleLibrary.Client.request()\nLegacyClient.request()\n// ExampleLibrary.Client.request()\nlet text = \"ExampleLibrary.Client.request()\"\nlet prose = \"\"\"\nExampleLibrary.Client.request()\n\"\"\"\n/* outer /* inner */\nExampleLibrary.Client.request()\n*/\n",
    )]);
    assert_eq!(
        describe(&analyses(repo.path(), &[swift_contract])[0].usages),
        vec![
            "import Sources/App.swift:1:18 ExampleLibrary",
            "call Sources/App.swift:3:1 ExampleLibrary.Client.request",
            "call Sources/App.swift:4:1 ExampleLibrary.Client.request",
        ]
    );

    let repo = Repo::new(&[(
        "Sources/Dynamic.swift",
        "let type = NSClassFromString(runtimeName)\nlet symbol = dlsym(handle, symbolName)\nπNSClassFromString(runtimeName)\nworker.perform(task)\n// NSProtocolFromString(name)\n",
    )]);
    let dynamic =
        offing::port::usage::dynamic_references::find_swift_dynamic_references(repo.path(), None)
            .unwrap();
    assert_eq!(
        dynamic
            .iter()
            .map(|item| (item.line as i64, item.column as i64, item.reference.clone()))
            .collect::<Vec<_>>(),
        vec![
            (
                1,
                12,
                "let type = NSClassFromString(runtimeName)".to_owned()
            ),
            (2, 14, "let symbol = dlsym(handle, symbolName)".to_owned()),
            (3, 2, "πNSClassFromString(runtimeName)".to_owned()),
        ]
    );
}

#[test]
fn normal_usage_scan_surfaces_scan_memory_exceeded() {
    let names: Vec<String> = (0..50)
        .map(|index| format!("src/file-{index}.ts"))
        .collect();
    let source = "import request from \"request\";\nrequest.get(\"/\");\n";
    let files: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), source)).collect();
    let repo = Repo::new(&files);
    let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let calls_clone = std::rc::Rc::clone(&calls);
    let mut options = SourceUsageOptions {
        parser: true,
        file_system: None,
        skips: None,
        memory_statistics: Some(Box::new(move || {
            calls_clone.set(calls_clone.get() + 1);
            (900.0 * 1024.0 * 1024.0, 1000.0 * 1024.0 * 1024.0)
        })),
    };
    let error = analyze_source_usage_with_options(
        repo.path(),
        &[js_contract(SourceLanguage::Typescript)],
        &mut options,
    )
    .unwrap_err();
    assert_eq!(error.name, "ScanMemoryError");
    assert_eq!(error.code.as_deref(), Some("scan-memory-exceeded"));
    assert!(
        error
            .message
            .contains("heap reached 900 MB of its 1000 MB limit"),
        "{}",
        error.message
    );
    assert!(calls.get() > 0);
}

#[test]
fn rust_globs_local_paths_and_associated_functions() {
    let contract_rust = contract(
        "tempdir",
        vec![
            import(SourceLanguage::Rust, "tempdir"),
            call(SourceLanguage::Rust, "tempdir", &["TempDir::new"]),
        ],
    );
    let repo = Repo::new(&[(
        "src/main.rs",
        "use tempdir::TempDir;\nfn a() { let d = TempDir::new(\"x\"); }\nfn b() { let d = tempdir::TempDir::new(\"y\"); }\nfn c() { let d = Other::new(\"z\"); }\nuse failure::*;\nfn d() { crate::failure::x(); self::failure::y(); super::failure::z(); }\n",
    )]);
    let result = analyses(repo.path(), &[contract_rust]);
    let calls: Vec<String> = result[0]
        .usages
        .iter()
        .filter(|usage| usage.kind == SourceUsageKind::Call)
        .map(|usage| {
            format!(
                "{}:{}",
                usage.location.path,
                usage.location.line.unwrap() as i64
            )
        })
        .collect();
    assert_eq!(calls, vec!["src/main.rs:2", "src/main.rs:3"]);
}

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::node_file_system::NodeFileSystem;
use offing::port::source_usage::{
    SourceUsageOptions, analyze_source_usage, analyze_source_usage_with_options,
};
use offing::types::{
    MigrationImpactLevel, ScanFileSystem, SourceLanguage, SourceUsage, SourceUsageContract,
    SourceUsageKind, UsageMatcher,
};
use serde_json::json;
use velella_ebb::types::domain::SymbolShape;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempRepo {
    root: PathBuf,
}

impl TempRepo {
    fn new(files: &[(&str, &str)]) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-usage-rust-{}-{id}", std::process::id()));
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

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn request_contract() -> SourceUsageContract {
    let matchers = [
        (SourceLanguage::Typescript, true),
        (SourceLanguage::Javascript, true),
    ]
    .into_iter()
    .flat_map(|(language, _)| {
        [
            UsageMatcher::Import {
                language,
                module: "request".into(),
            },
            UsageMatcher::Call {
                language,
                module: "request".into(),
                targets: vec![
                    "default".into(),
                    "get".into(),
                    "post".into(),
                    "Client".into(),
                    "defaults.get".into(),
                ],
            },
        ]
    })
    .collect();
    SourceUsageContract {
        id: "request".into(),
        matchers,
    }
}

fn summary(usages: &[SourceUsage]) -> Vec<String> {
    usages
        .iter()
        .map(|usage| {
            format!(
                "{} {}:{} {}",
                match usage.kind {
                    SourceUsageKind::Import => "import",
                    SourceUsageKind::Call => "call",
                    SourceUsageKind::ConfigKey => "config-key",
                    SourceUsageKind::Symbol => "symbol",
                },
                usage.location.path,
                usage.location.line.unwrap_or(0.0) as i64,
                usage.symbol
            )
        })
        .collect()
}

fn exact_summary(usages: &[SourceUsage]) -> Vec<String> {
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

#[test]
fn locates_javascript_and_typescript_imports_and_alias_aware_calls() {
    let repo = TempRepo::new(&[
        (
            "src/client.ts",
            "import legacyRequest from \"request\";\nlegacyRequest.get(\"https://example.com\");\nconst text = \"legacyRequest.post()\";\n// legacyRequest.post(\"ignored\");\n",
        ),
        (
            "src/worker.cjs",
            "const { post: send } = require(\"request\");\nsend({ url: \"https://example.com\" });\n",
        ),
        (
            "node_modules/request/index.js",
            "module.exports = request;\nrequest.get();\n",
        ),
    ]);
    let analyses = analyze_source_usage(repo.path(), &[request_contract()], None).unwrap();
    let analysis = &analyses[0];
    assert_eq!(analysis.usages.len(), 4);
    assert_eq!(
        summary(&analysis.usages),
        vec![
            "import src/client.ts:1 request",
            "call src/client.ts:2 request.get",
            "import src/worker.cjs:1 request",
            "call src/worker.cjs:2 request.post",
        ]
    );
    assert_eq!(analysis.impact.usage_count, 4.0);
    assert_eq!(analysis.impact.affected_files, 2.0);
    assert_eq!(analysis.impact.level, MigrationImpactLevel::Medium);
}

#[test]
fn locates_python_imports_imported_calls_and_config_keys() {
    let repo = TempRepo::new(&[
        (
            "app.py",
            "import nose as legacy\nlegacy.run()\nfrom nose import main as nose_main\nnose_main()\n",
        ),
        (
            "settings.py",
            "TEST_RUNNER = \"django_nose.NoseTestSuiteRunner\"\n",
        ),
        ("setup.cfg", "[aliases]\ntest_suite = nose.collector\n"),
    ]);
    let contracts = vec![
        SourceUsageContract {
            id: "nose".into(),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Python,
                    module: "nose".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Python,
                    module: "nose".into(),
                    targets: vec!["run".into(), "main".into()],
                },
                UsageMatcher::ConfigKey {
                    language: SourceLanguage::Ini,
                    key: "test_suite".into(),
                    value_includes: Some("nose.collector".into()),
                },
            ],
        },
        SourceUsageContract {
            id: "django-nose".into(),
            matchers: vec![UsageMatcher::ConfigKey {
                language: SourceLanguage::Python,
                key: "TEST_RUNNER".into(),
                value_includes: Some("django_nose".into()),
            }],
        },
    ];
    let analyses = analyze_source_usage(repo.path(), &contracts, None).unwrap();
    assert_eq!(analyses[0].usages.len(), 5);
    assert_eq!(analyses[1].usages.len(), 1);
    assert_eq!(analyses[1].usages[0].location.line, Some(1.0));
    assert_eq!(analyses[1].usages[0].location.column, Some(1.0));
}

#[test]
fn reports_no_usages_for_lookalikes_in_comments_and_strings() {
    let repo = TempRepo::new(&[(
        "src/clean.ts",
        "// import request from \"request\";\nconst example = \"request.get()\";\nexport function requestFactory() {}\n",
    )]);
    let analyses = analyze_source_usage(repo.path(), &[request_contract()], None).unwrap();
    assert!(analyses[0].usages.is_empty());
    assert_eq!(analyses[0].impact.usage_count, 0.0);
    assert_eq!(analyses[0].impact.affected_files, 0.0);
    assert_eq!(analyses[0].impact.level, MigrationImpactLevel::None);
}

#[test]
fn evaluates_symbol_matchers_with_the_parser_and_ignores_them_in_the_regex_scanner() {
    let repo = TempRepo::new(&[(
        "src/app.js",
        "import { render } from 'react-dom';\nrender(app, root);\n",
    )]);
    let contracts = vec![SourceUsageContract {
        id: "react-dom-render".into(),
        matchers: vec![UsageMatcher::Symbol {
            language: SourceLanguage::Javascript,
            module: Some("react-dom".into()),
            symbol: "render".into(),
            shape: SymbolShape::Call,
            option: None,
            argument: None,
            replacement: None,
        }],
    }];
    let parsed = analyze_source_usage(repo.path(), &contracts, None).unwrap();
    assert_eq!(
        exact_summary(&parsed[0].usages),
        vec!["symbol src/app.js:2:1 react-dom.render"]
    );
    let regex =
        analyze_source_usage(repo.path(), &contracts, Some(&json!({"parser": false}))).unwrap();
    assert!(regex[0].usages.is_empty());
}

#[test]
fn keeps_dependency_and_fixture_trees_out_of_ruby_usage_while_reading_them_for_other_languages() {
    let contracts = vec![
        SourceUsageContract {
            id: "active-record".into(),
            matchers: vec![UsageMatcher::Import {
                language: SourceLanguage::Ruby,
                module: "active_record".into(),
            }],
        },
        request_contract(),
    ];
    let repo = TempRepo::new(&[
        ("app/models/user.rb", "require \"active_record\"\n"),
        (
            "vendor/bundle/active_record.rb",
            "require \"active_record\"\n",
        ),
        ("spec/fixtures/record.rb", "require \"active_record\"\n"),
        (
            "vendor/legacy/client.ts",
            "import legacyRequest from \"request\";\nlegacyRequest.get(\"https://example.com\");\n",
        ),
    ]);
    let analyses = analyze_source_usage(repo.path(), &contracts, None).unwrap();
    assert_eq!(
        summary(&analyses[0].usages),
        vec!["import app/models/user.rb:1 active_record"]
    );
    assert_eq!(
        summary(&analyses[1].usages),
        vec![
            "import vendor/legacy/client.ts:1 request",
            "call vendor/legacy/client.ts:2 request.get",
        ]
    );
}

#[test]
fn same_usage_in_two_files_is_reported_once_per_file() {
    let source = "import request from \"request\";\nrequest(\"https://example.com\");\n";
    let repo = TempRepo::new(&[("a/one.ts", source), ("b/two.ts", source)]);
    let analyses = analyze_source_usage(repo.path(), &[request_contract()], None).unwrap();
    let paths: BTreeSet<&str> = analyses[0]
        .usages
        .iter()
        .map(|usage| usage.location.path.as_str())
        .collect();
    assert_eq!(
        paths.into_iter().collect::<Vec<_>>(),
        vec!["a/one.ts", "b/two.ts"]
    );
    let count = |path: &str| {
        analyses[0]
            .usages
            .iter()
            .filter(|usage| usage.location.path == path)
            .count()
    };
    assert_eq!(count("a/one.ts"), count("b/two.ts"));
    assert!(count("a/one.ts") >= 2);
}

#[test]
fn analysis_reads_the_first_file_before_it_has_statted_the_rest_of_the_tree() {
    let mut files = Vec::new();
    let contents: Vec<(String, String)> = (0..60)
        .map(|index| {
            (
                format!("src/file-{index}.ts"),
                format!(
                    "import request from \"request\";\nrequest(\"https://example.com/{index}\");\n"
                ),
            )
        })
        .collect();
    for (path, text) in &contents {
        files.push((path.as_str(), text.as_str()));
    }
    let repo = TempRepo::new(&files);

    struct CountingFs {
        inner: NodeFileSystem,
        statted: RefCell<usize>,
        statted_at_first_read: RefCell<i32>,
    }
    impl ScanFileSystem for CountingFs {
        fn read_directory(
            &self,
            path: &str,
        ) -> std::io::Result<Vec<offing::types::DirectoryEntry>> {
            self.inner.read_directory(path)
        }
        fn read_bytes(&self, path: &str) -> std::io::Result<Vec<u8>> {
            self.inner.read_bytes(path)
        }
        fn read_text(&self, path: &str) -> std::io::Result<String> {
            let mut first = self.statted_at_first_read.borrow_mut();
            if *first == -1 {
                *first = *self.statted.borrow() as i32;
            }
            self.inner.read_text(path)
        }
        fn size(&self, path: &str) -> std::io::Result<u64> {
            *self.statted.borrow_mut() += 1;
            self.inner.size(path)
        }
        fn stat(&self, path: &str) -> std::io::Result<offing::types::FileStat> {
            self.inner.stat(path)
        }
        fn exists(&self, path: &str) -> std::io::Result<bool> {
            self.inner.exists(path)
        }
        fn real_path(&self, path: &str) -> std::io::Result<String> {
            self.inner.real_path(path)
        }
        fn write_text(&self, path: &str, content: &str) -> std::io::Result<()> {
            self.inner.write_text(path, content)
        }
        fn write_text_atomically(&self, path: &str, content: &str) -> std::io::Result<()> {
            self.inner.write_text_atomically(path, content)
        }
        fn copy(&self, from: &str, to: &str) -> std::io::Result<()> {
            self.inner.copy(from, to)
        }
        fn make_temporary_directory(&self, prefix: &str) -> std::io::Result<String> {
            self.inner.make_temporary_directory(prefix)
        }
        fn remove(&self, path: &str) -> std::io::Result<()> {
            self.inner.remove(path)
        }
    }

    let fs = CountingFs {
        inner: NodeFileSystem,
        statted: RefCell::new(0),
        statted_at_first_read: RefCell::new(-1),
    };
    let mut options = SourceUsageOptions {
        parser: true,
        file_system: Some(&fs),
        skips: None,
    };
    let analyses =
        analyze_source_usage_with_options(repo.path(), &[request_contract()], &mut options)
            .unwrap();
    assert_eq!(analyses[0].usages.len(), 120);
    let at_first = *fs.statted_at_first_read.borrow();
    assert!(at_first > 0 && at_first < 60, "statted {at_first}");
}

#[test]
fn parses_the_usage_parity_fixtures_and_lists_engine_differences() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/usage-parity");
    let repo_path = fixture.to_str().unwrap();
    let corpus_contracts = vec![
        request_contract(),
        SourceUsageContract {
            id: "requests".into(),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Python,
                    module: "requests".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Python,
                    module: "requests".into(),
                    targets: vec!["get".into(), "post".into()],
                },
            ],
        },
        SourceUsageContract {
            id: "node-modules".into(),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Javascript,
                    module: "node:fs/promises".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Javascript,
                    module: "node:fs/promises".into(),
                    targets: vec![
                        "readFile".into(),
                        "writeFile".into(),
                        "mkdir".into(),
                        "readdir".into(),
                        "rm".into(),
                    ],
                },
                UsageMatcher::Import {
                    language: SourceLanguage::Javascript,
                    module: "node:path".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Javascript,
                    module: "node:path".into(),
                    targets: vec![
                        "join".into(),
                        "resolve".into(),
                        "dirname".into(),
                        "relative".into(),
                    ],
                },
            ],
        },
    ];
    let regex = analyze_source_usage(
        repo_path,
        &corpus_contracts,
        Some(&json!({"parser": false})),
    )
    .unwrap();
    let parsed = analyze_source_usage(repo_path, &corpus_contracts, None).unwrap();
    let collect = |analyses: &[offing::types::SourceUsageAnalysis]| -> BTreeSet<String> {
        analyses
            .iter()
            .flat_map(|analysis| {
                analysis.usages.iter().map(move |usage| {
                    format!(
                        "{} {} {}:{} {}",
                        analysis.contract_id,
                        match usage.kind {
                            SourceUsageKind::Import => "import",
                            SourceUsageKind::Call => "call",
                            SourceUsageKind::ConfigKey => "config-key",
                            SourceUsageKind::Symbol => "symbol",
                        },
                        usage.location.path,
                        usage.location.line.unwrap_or(0.0) as i64,
                        usage.symbol
                    )
                })
            })
            .collect()
    };
    let regex_hits = collect(&regex);
    let parsed_hits = collect(&parsed);
    let shared: Vec<&String> = regex_hits.intersection(&parsed_hits).collect();
    let only_regex: Vec<String> = regex_hits.difference(&parsed_hits).cloned().collect();
    let only_tree: Vec<String> = parsed_hits.difference(&regex_hits).cloned().collect();
    assert!(shared.len() >= 20);
    assert_eq!(only_regex, vec!["request call view.tsx:4 request.get"]);
    assert_eq!(
        only_tree,
        vec![
            "request call modern.mts:10 request.get",
            "request call modern.mts:15 request.get",
            "request call modern.mts:8 request.post",
            "request import modern.mts:5 request",
            "requests call modern.py:6 requests.get",
        ]
    );
}

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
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

#[cfg(unix)]
#[test]
fn skips_unreadable_directories_and_keeps_usages_from_the_rest_of_the_tree() {
    use std::os::unix::fs::PermissionsExt;
    let repo = TempRepo::new(&[
        (
            "src/client.ts",
            "import legacyRequest from \"request\";\nlegacyRequest.get(\"https://example.com\");\n",
        ),
        (
            "locked/hidden.ts",
            "import legacyRequest from \"request\";\nlegacyRequest.get(\"https://example.com\");\n",
        ),
    ]);
    let locked = repo.root.join("locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::read_dir(&locked).is_ok();
    let analyses = analyze_source_usage(repo.path(), &[request_contract()], None).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    if readable {
        return;
    }
    assert_eq!(
        summary(&analyses[0].usages),
        vec![
            "import src/client.ts:1 request",
            "call src/client.ts:2 request.get"
        ]
    );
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
        memory_statistics: None,
    };
    let analyses =
        analyze_source_usage_with_options(repo.path(), &[request_contract()], &mut options)
            .unwrap();
    assert_eq!(analyses[0].usages.len(), 120);
    let at_first = *fs.statted_at_first_read.borrow();
    assert!(at_first > 0 && at_first < 60, "statted {at_first}");
}

#[derive(Clone, Debug, PartialEq)]
struct ParityDifferences {
    shared: Vec<String>,
    only_regex: Vec<String>,
    only_tree_sitter: Vec<String>,
}

struct RepositoryParity {
    corpus: ParityDifferences,
    registry: ParityDifferences,
    invalid_corpus_only_regex: Vec<String>,
}

fn corpus_contracts() -> Vec<SourceUsageContract> {
    let mut request_matchers = Vec::new();
    for language in [SourceLanguage::Javascript, SourceLanguage::Typescript] {
        request_matchers.push(UsageMatcher::Import {
            language,
            module: "request".into(),
        });
        request_matchers.push(UsageMatcher::Call {
            language,
            module: "request".into(),
            targets: vec!["default".into(), "get".into(), "post".into()],
        });
    }
    let mut node_matchers = Vec::new();
    for language in [SourceLanguage::Javascript, SourceLanguage::Typescript] {
        node_matchers.extend([
            UsageMatcher::Import {
                language,
                module: "node:fs/promises".into(),
            },
            UsageMatcher::Call {
                language,
                module: "node:fs/promises".into(),
                targets: ["readFile", "writeFile", "mkdir", "readdir", "rm"]
                    .iter()
                    .map(|target| (*target).into())
                    .collect(),
            },
            UsageMatcher::Import {
                language,
                module: "node:path".into(),
            },
            UsageMatcher::Call {
                language,
                module: "node:path".into(),
                targets: ["join", "resolve", "dirname", "relative"]
                    .iter()
                    .map(|target| (*target).into())
                    .collect(),
            },
            UsageMatcher::Import {
                language,
                module: "node:assert/strict".into(),
            },
            UsageMatcher::Call {
                language,
                module: "node:assert/strict".into(),
                targets: ["default", "equal", "deepEqual"]
                    .iter()
                    .map(|target| (*target).into())
                    .collect(),
            },
        ]);
    }
    vec![
        SourceUsageContract {
            id: "request".into(),
            matchers: request_matchers,
        },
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
            matchers: node_matchers,
        },
    ]
}

fn registry_contracts() -> Vec<SourceUsageContract> {
    let value: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/usage-parity/registry-contracts.json"
    ))
    .unwrap();
    assert_eq!(
        value["baseline"],
        "52da4272b3bb7ca75d0ce2c981af70c2c40c07d2"
    );
    serde_json::from_value(value["contracts"].clone()).unwrap()
}

fn usage_kind_name(kind: SourceUsageKind) -> &'static str {
    match kind {
        SourceUsageKind::Import => "import",
        SourceUsageKind::Call => "call",
        SourceUsageKind::ConfigKey => "config-key",
        SourceUsageKind::Symbol => "symbol",
    }
}

fn parity_identifier(contract_id: &str, usage: &SourceUsage) -> String {
    format!(
        "{contract_id} {} {}:{} {}",
        usage_kind_name(usage.kind),
        usage.location.path,
        usage.location.line.unwrap_or(0.0) as i64,
        usage.symbol
    )
}

fn parity_language(path: &Path) -> Option<SourceLanguage> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "js" | "jsx" | "mjs" | "cjs" => Some(SourceLanguage::Javascript),
        "ts" | "tsx" | "mts" | "cts" => Some(SourceLanguage::Typescript),
        "py" => Some(SourceLanguage::Python),
        _ => None,
    }
}

fn parity_files(
    directory: &Path,
    root: &Path,
    files: &mut Vec<(PathBuf, String)>,
) -> Result<(), String> {
    let mut entries = std::fs::read_dir(directory)
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let file_type = entry.file_type().map_err(|error| error.to_string())?;
        if file_type.is_dir() {
            parity_files(&path, root, files)?;
        } else if file_type.is_file() && parity_language(&path).is_some() {
            let relative = path
                .strip_prefix(root)
                .map_err(|error| error.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            files.push((path, relative));
        }
    }
    Ok(())
}

fn parity_regex_hits(
    root: &str,
    contracts: &[SourceUsageContract],
) -> Result<BTreeSet<String>, String> {
    let analyses = analyze_source_usage(root, contracts, Some(&json!({"parser": false})))
        .map_err(|error| error.message)?;
    Ok(analyses
        .iter()
        .flat_map(|analysis| {
            analysis
                .usages
                .iter()
                .map(move |usage| parity_identifier(&analysis.contract_id, usage))
        })
        .collect())
}

fn parity_parsed_hits(
    root: &str,
    contracts: &[SourceUsageContract],
) -> Result<BTreeSet<String>, String> {
    let root_path = Path::new(root);
    let mut files = Vec::new();
    parity_files(root_path, root_path, &mut files)?;
    files.sort_by(|left, right| left.1.cmp(&right.1));
    let mut hits = BTreeSet::new();
    for (absolute, relative) in files {
        let source = std::fs::read_to_string(&absolute).map_err(|error| error.to_string())?;
        let language =
            parity_language(&absolute).ok_or_else(|| format!("{relative} has no language"))?;
        let parsed = if language == SourceLanguage::Python {
            offing::port::usage::python::analyze_python_source(&relative, &source, contracts)
        } else {
            offing::port::usage::javascript::analyze_javascript_file(
                &relative, language, &source, contracts,
            )
        }
        .map_err(|error| error.message)?;
        let parsed = parsed.ok_or_else(|| format!("{relative} parsed"))?;
        for (contract_id, usages) in parsed.by_contract {
            for usage in usages {
                hits.insert(parity_identifier(&contract_id, &usage));
            }
        }
    }
    Ok(hits)
}

fn parity_differences(
    root: &str,
    contracts: &[SourceUsageContract],
) -> Result<ParityDifferences, String> {
    let regex = parity_regex_hits(root, contracts)?;
    let parsed = parity_parsed_hits(root, contracts)?;
    Ok(ParityDifferences {
        shared: regex.intersection(&parsed).cloned().collect(),
        only_regex: regex.difference(&parsed).cloned().collect(),
        only_tree_sitter: parsed.difference(&regex).cloned().collect(),
    })
}

fn is_not_a_call_of_the_import(root: &str, entry: &str) -> bool {
    let parts: Vec<&str> = entry.split(' ').collect();
    if parts.len() < 4 {
        return false;
    }
    let location = parts[2];
    let symbol = parts[3];
    let Some((path, line)) = location.rsplit_once(':') else {
        return false;
    };
    let Ok(line) = line.parse::<usize>() else {
        return false;
    };
    let Ok(source) = std::fs::read_to_string(Path::new(root).join(path)) else {
        return false;
    };
    let lines = offing::port::usage::support::split_lines(&source);
    let Some(text) = lines.get(line.saturating_sub(1)) else {
        return false;
    };
    let name = symbol.rsplit('.').next().unwrap_or(symbol);
    let member_call = offing::port::usage::support::regex(&format!(r"\.\s*{name}\s*\("))
        .ok()
        .is_some_and(|pattern| pattern.is_match(text).unwrap_or(false))
        && !offing::port::usage::support::regex(&format!(r"(?<![A-Za-z0-9_$.]){name}\s*\("))
            .ok()
            .is_some_and(|pattern| pattern.is_match(text).unwrap_or(false));
    let signature =
        offing::port::usage::support::regex(&format!(r"^\s*{name}\s*\(.*\)\s*:\s*[^;]+;\s*$"))
            .ok()
            .is_some_and(|pattern| pattern.is_match(text).unwrap_or(false));
    member_call || signature
}

fn copy_parity_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|error| error.to_string())?;
    for entry in std::fs::read_dir(from).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|error| error.to_string())?;
        if file_type.is_dir() {
            if entry.file_name() == "node_modules" {
                continue;
            }
            copy_parity_tree(&path, &to.join(entry.file_name()))?;
        } else if file_type.is_file() {
            let extension = path.extension().and_then(|value| value.to_str());
            let allowed = matches!(
                extension,
                None | Some("ts" | "tsx" | "js" | "mjs" | "cjs" | "py")
            );
            if allowed {
                std::fs::copy(&path, to.join(entry.file_name()))
                    .map_err(|error| error.to_string())?;
            }
        }
    }
    Ok(())
}

fn compute_repository_parity() -> Result<RepositoryParity, String> {
    let worktree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("offing-usage-parity-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let compute = || -> Result<RepositoryParity, String> {
        for directory in ["src", "tools", "benchmarks", "examples"] {
            copy_parity_tree(&worktree.join(directory), &root.join(directory))?;
        }
        let corpus_contracts = corpus_contracts();
        let registry = registry_contracts();
        let corpus_ids: BTreeSet<String> = corpus_contracts
            .iter()
            .map(|contract| contract.id.clone())
            .collect();
        let registry_ids: BTreeSet<String> = registry
            .iter()
            .map(|contract| contract.id.clone())
            .collect();
        assert!(
            corpus_ids.is_disjoint(&registry_ids),
            "corpus and registry contract ids collide"
        );
        let mut all = corpus_contracts;
        all.extend(registry.clone());
        let root_text = root.to_str().ok_or("non-UTF-8 corpus root")?;
        let differences = parity_differences(root_text, &all)?;
        let keep = |ids: &BTreeSet<String>| {
            let mine = |entry: &String| {
                entry
                    .split_once(' ')
                    .is_some_and(|(id, _)| ids.contains(id))
            };
            ParityDifferences {
                shared: differences
                    .shared
                    .iter()
                    .filter(|entry| mine(entry))
                    .cloned()
                    .collect(),
                only_regex: differences
                    .only_regex
                    .iter()
                    .filter(|entry| mine(entry))
                    .cloned()
                    .collect(),
                only_tree_sitter: differences
                    .only_tree_sitter
                    .iter()
                    .filter(|entry| mine(entry))
                    .cloned()
                    .collect(),
            }
        };
        let corpus = keep(&corpus_ids);
        let invalid_corpus_only_regex = corpus
            .only_regex
            .iter()
            .filter(|entry| !is_not_a_call_of_the_import(root_text, entry))
            .cloned()
            .collect();
        Ok(RepositoryParity {
            corpus,
            registry: keep(&registry_ids),
            invalid_corpus_only_regex,
        })
    };
    let result = compute();
    let _ = std::fs::remove_dir_all(&root);
    result
}

static REPOSITORY_PARITY: OnceLock<Result<RepositoryParity, String>> = OnceLock::new();

fn repository_parity() -> &'static RepositoryParity {
    REPOSITORY_PARITY
        .get_or_init(compute_repository_parity)
        .as_ref()
        .unwrap_or_else(|error| panic!("repository parity failed: {error}"))
}

fn parity_fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/usage-parity")
}

#[test]
fn parses_the_usage_parity_fixtures_and_lists_engine_differences() {
    let fixture = parity_fixture_path();
    let differences = parity_differences(fixture.to_str().unwrap(), &corpus_contracts()).unwrap();
    assert!(differences.shared.len() >= 20);
    assert_eq!(
        differences.only_regex,
        vec!["request call view.tsx:4 request.get"]
    );
    assert_eq!(
        differences.only_tree_sitter,
        vec![
            "request call modern.mts:10 request.get",
            "request call modern.mts:15 request.get",
            "request call modern.mts:8 request.post",
            "request import modern.mts:5 request",
            "requests call modern.py:6 requests.get",
        ]
    );
}

#[test]
fn registry_contracts_on_fixtures_differ_only_by_parser_visible_forms() {
    let registry = registry_contracts();
    assert!(registry.len() > 50);
    let fixture = parity_fixture_path();
    let differences = parity_differences(fixture.to_str().unwrap(), &registry).unwrap();
    assert!(differences.shared.len() >= 10);
    assert_eq!(
        differences.only_regex,
        vec!["npm.package.request.deprecated call view.tsx:4 request.get"]
    );
    assert_eq!(
        differences.only_tree_sitter,
        vec![
            "npm.package.request.deprecated call modern.mts:10 request.get",
            "npm.package.request.deprecated call modern.mts:15 request.get",
            "npm.package.request.deprecated call modern.mts:8 request.post",
            "npm.package.request.deprecated import modern.mts:5 request",
        ]
    );
}

#[test]
fn repository_sources_lose_nothing_and_drop_only_false_regex_calls() {
    let parity = repository_parity();
    assert!(parity.corpus.shared.len() >= 100);
    assert!(!parity.corpus.only_regex.is_empty());
    assert!(
        parity.invalid_corpus_only_regex.is_empty(),
        "{:?}",
        parity.invalid_corpus_only_regex
    );
    assert_eq!(parity.corpus.only_tree_sitter, Vec::<String>::new());
}

#[test]
fn repository_sources_registry_contracts_agree_between_engines() {
    let parity = repository_parity();
    assert_eq!(parity.registry.only_regex, Vec::<String>::new());
    assert_eq!(parity.registry.only_tree_sitter, Vec::<String>::new());
}

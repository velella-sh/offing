mod package_common;

use offing::port::detectors::npm;
use offing::port::detectors::python;
use offing::port::upgrade::lock_graph;
use offing::port::usage::mentions;
use offing::types::SourceLanguage;
use package_common::{TempRepo, TestMasking};
use serde_json::json;

#[test]
fn mentions_usage_text_drops_declaration_sections_and_quotes_scripts() {
    let contents = "{\"name\":\"x\",\"dependencies\":{\"node-schedule\":\"1\"},\"scripts\":{\"start\":\"node-schedule index.js\"},\"version\":\"1.0.0\"}";
    let text = mentions::usage_text("package.json", contents).unwrap();
    assert_eq!(
        text,
        "{\"name\":\"x\",\"scripts\":{\"start\":\"node-schedule index.js\"},\"version\":\"1.0.0\"}\n\" node-schedule index.js \""
    );
    assert_eq!(
        mentions::usage_text("other.ts", "content").unwrap(),
        "content"
    );
    assert_eq!(mentions::usage_text("package.json", "{bad").unwrap(), "");
    assert_eq!(mentions::usage_text("package.json", "null").unwrap(), "");
    let empty_scripts = "{\"dependencies\":{\"a\":\"1\"},\"scripts\":{}}";
    assert_eq!(
        mentions::usage_text("package.json", empty_scripts).unwrap(),
        "{\"scripts\":{}}\n"
    );
    assert_eq!(
        mentions::usage_text("package.json", "{\"2\":\"b\",\"1\":\"a\"}").unwrap(),
        "{\"1\":\"a\",\"2\":\"b\"}\n"
    );
}

#[test]
fn mentions_scan_source_configuration_and_skip_declarations_and_ignored_files() {
    let repo = TempRepo::with_files(
        "mentions",
        &[
            (
                "package.json",
                "{\"dependencies\":{\"only-dep\":\"1\"},\"scripts\":{\"start\":\"node-schedule index.js\"}}\n",
            ),
            (
                "src/use.ts",
                "const x = \"node-schedule\";\nconst y = 'node-schedule/sub';\n",
            ),
            ("config.yml", "plugins:\n  - node-schedule\n"),
            ("node_modules/dep/index.js", "\"node-schedule\"\n"),
            ("dist/bundle.js", "\"node-schedule\"\n"),
            ("yarn.lock", "node-schedule@1:\n  version \"1.0.0\"\n"),
            ("style.vue", "\"node-schedule\"\n"),
        ],
    );
    let names = vec!["node-schedule".to_owned(), "only-dep".to_owned()];
    let found = mentions::package_mentions_typed(repo.path(), &names, None).unwrap();
    let mut paths: Vec<String> = found["node-schedule"]
        .iter()
        .map(|entry| entry["location"]["path"].as_str().unwrap().to_owned())
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        vec!["config.yml", "package.json", "src/use.ts", "style.vue"]
    );
    assert!(found["only-dep"].is_empty());

    let value = mentions::package_mentions(repo.path(), &json!(["node-schedule"]), None).unwrap();
    assert_eq!(value["node-schedule"].as_array().map(Vec::len), Some(4));
}

#[test]
fn mentions_scan_preserves_injected_filesystem_traversal_order() {
    let memory = json!({
        "/mem/z.ts": "const z = \"node-schedule\";\n",
        "/mem/nested/b.ts": "import \"node-schedule\";\n",
        "/mem/nested/a.ts": "import \"node-schedule\";\n",
        "/mem/a.ts": "const a = 'node-schedule';\n"
    });
    let found =
        mentions::package_mentions_typed("/mem", &["node-schedule".to_owned()], Some(&memory))
            .unwrap();
    let paths: Vec<&str> = found["node-schedule"]
        .iter()
        .map(|entry| entry["location"]["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, vec!["z.ts", "a.ts", "nested/b.ts", "nested/a.ts"]);
}

#[test]
fn lock_graph_shortest_paths_labels_sections_and_defensive_helpers() {
    let graph = json!({
        "edges": {
            "a": ["c", "b"],
            "b": ["d"],
            "c": ["d"],
            "d": [],
            "zed": ["d"]
        },
        "roots": ["a", "zed"],
        "labels": {"d": "D label"}
    });
    let chain = lock_graph::locked_chain(&graph, "d").unwrap().unwrap();
    assert_eq!(chain, vec![json!("zed"), json!("D label")]);
    let labeled = json!({
        "edges": {"a": ["b"], "b": []},
        "roots": ["a"],
        "labels": {"b": "Bee"}
    });
    assert_eq!(
        lock_graph::locked_chain(&labeled, "b").unwrap(),
        Some(vec![json!("a"), json!("Bee")])
    );
    assert_eq!(lock_graph::locked_chain(&labeled, "missing").unwrap(), None);
    assert_eq!(
        lock_graph::shortest_path(&[("r".into(), vec!["t".into()])], &["r".into()], "t"),
        Some(vec!["r".into(), "t".into()])
    );
    assert_eq!(lock_graph::object(&json!(null)).unwrap(), json!({}));
    assert_eq!(lock_graph::object(&json!({"a":1})).unwrap(), json!({"a":1}));
    assert_eq!(
        lock_graph::list(&json!([1, 2])).unwrap(),
        vec![json!(1), json!(2)]
    );
    assert!(lock_graph::list(&json!({"a":1})).unwrap().is_empty());
    assert!(lock_graph::is_record(&json!({})).unwrap());
    assert!(!lock_graph::is_record(&json!([])).unwrap());
    let entry = json!({
        "require": {"a": 1, "b": 2},
        "require-dev": {"b": 3, "c": 4},
        "other": {"d": 5}
    });
    assert_eq!(
        lock_graph::sections(&entry, &["require".into(), "require-dev".into()]).unwrap(),
        vec!["a", "b", "c"]
    );
}

#[test]
fn specifiers_read_code_not_comments_strings_or_computed_names() {
    let source = [
        "import Router from \"npm:koa-router@>=10.0.0\";",
        "export * from \"jsr:@std/path@1.0.0\";",
        "const lazy = await import(\"npm:/@scope/name@^1/sub\");",
        "// import x from \"npm:commented@1\";",
        "const text = 'import x from \"npm:quoted@1\"';",
        "const built = await import(`npm:left-pad@${version}`);",
        "const joined = require(\"npm:\" + name);",
    ]
    .join("\n");
    let masking = TestMasking::new(&[
        (
            "// import x from \"npm:commented@1\";",
            "                                       ",
        ),
        (
            "const text = 'import x from \"npm:quoted@1\"';",
            "                                                 ",
        ),
    ]);
    let parsed =
        npm::specifiers::import_specifiers_with(&source, SourceLanguage::Typescript, &masking)
            .unwrap();
    let literal: Vec<(&str, &str, &str, &str, f64)> = parsed
        .literal
        .iter()
        .map(|specifier| {
            (
                specifier.registry.as_str(),
                specifier.name.as_str(),
                specifier.range.as_str(),
                specifier.subpath.as_str(),
                specifier.line,
            )
        })
        .collect();
    assert_eq!(
        literal,
        vec![
            ("npm", "koa-router", ">=10.0.0", "", 1.0),
            ("jsr", "@std/path", "1.0.0", "", 2.0),
            ("npm", "@scope/name", "^1", "/sub", 3.0),
        ]
    );
    let start = parsed.literal[0].start as usize;
    assert!(source[start..].starts_with("npm:koa-router"));
    assert_eq!(
        parsed
            .computed
            .iter()
            .map(|entry| entry.line)
            .collect::<Vec<_>>(),
        vec![6.0, 7.0]
    );

    let unicode = "const emoji = \"😀\"; import x from \"npm:left-pad@1.3.1\";";
    let parsed = npm::specifiers::import_specifiers_with(
        unicode,
        SourceLanguage::Typescript,
        &TestMasking::identity(),
    )
    .unwrap();
    assert_eq!(parsed.literal.len(), 1);
    let offset = unicode[..unicode.find("npm:").unwrap()]
        .encode_utf16()
        .count() as f64;
    assert_eq!(parsed.literal[0].start, offset);
    assert_eq!(parsed.literal[0].column, offset + 1.0);
}

#[test]
fn npm_script_dependencies_are_findings_and_unclassified_references() {
    let rules = npm::index::load_all_rules().unwrap();
    let repo = TempRepo::with_files(
        "npm-scripts",
        &[(
            "serve.ts",
            "import Router from \"npm:koa-router@^10.0.0\";\nimport \"jsr:@std/assert@1\";\nconst lazy = await import(`npm:left-pad@${version}`);\nnew Router();\n",
        )],
    );
    let masking = TestMasking::identity();
    let analysis =
        npm::scripts::scan_scripts_with_rules(repo.path(), &masking, || Ok(rules.package.clone()))
            .unwrap();
    assert_eq!(analysis.findings.len(), 1);
    let finding = &analysis.findings[0];
    assert_eq!(finding.rule_id, "npm.package.koa-router.deprecated");
    assert_eq!(finding.location.path, "serve.ts");
    assert_eq!(finding.location.line, Some(1.0));
    assert_eq!(finding.usages.as_ref().map(Vec::len), Some(1));
    let usage = &finding.usages.as_ref().unwrap()[0];
    assert_eq!(usage.symbol, "npm:koa-router@^10.0.0");
    assert_eq!(usage.location.column, Some(21.0));
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|reference| (reference.component.as_str(), reference.reference.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("import", "npm:left-pad@${version}"),
            ("jsr", "jsr:@std/assert@1"),
        ]
    );
}

#[test]
fn classifier_entries_keep_literal_text_escapes_and_utf16_offsets() {
    let tokens = [
        r#""Topic :: Say \"Hi\" and \\ keep going""#,
        "'Programming Language :: Python :: 3.11'",
    ];
    let source = format!(
        "[project]\nclassifiers = [\n  {},\n  {}\n]\n",
        tokens[0], tokens[1]
    );
    let lists = python::classifiers::parsed_classifier_lists(&source);
    assert_eq!(lists.len(), 1);
    let entries = lists[0]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    let pairs: Vec<(String, f64, String)> = entries
        .iter()
        .map(|entry| {
            let start = entry["start"].as_u64().unwrap() as usize;
            let end = entry["end"].as_u64().unwrap() as usize;
            let slice: String = source.encode_utf16().collect::<Vec<u16>>()[start..end]
                .iter()
                .map(|unit| char::from_u32(*unit as u32).unwrap())
                .collect();
            (
                slice,
                entry["line"].as_f64().unwrap(),
                entry["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        vec![
            (
                tokens[0].to_owned(),
                3.0,
                "Topic :: Say \"Hi\" and \\ keep going".to_owned()
            ),
            (
                tokens[1].to_owned(),
                4.0,
                "Programming Language :: Python :: 3.11".to_owned()
            ),
        ]
    );
    assert!(
        python::classifiers::parsed_classifier_lists("[project]\nclassifiers = [3.11]\n")
            .is_empty()
    );

    let unicode = "[project]\nname = \"😀\"\nclassifiers = [\n  \"Programming Language :: Python :: 3.9\"\n]\n";
    let lists = python::classifiers::parsed_classifier_lists(unicode);
    let entry = &lists[0]["entries"][0];
    let units: Vec<u16> = unicode.encode_utf16().collect();
    let slice = String::from_utf16(
        &units[entry["start"].as_u64().unwrap() as usize..entry["end"].as_u64().unwrap() as usize],
    )
    .unwrap();
    assert_eq!(slice, "\"Programming Language :: Python :: 3.9\"");
}

#[test]
fn npm_lock_object_helpers_use_utf16_code_units_for_strings() {
    use offing::port::detectors::npm::lockfiles::shared::{
        js_object_entries, js_object_keys, js_string_units,
    };
    assert_eq!(js_string_units("a😀b").len(), 4);
    assert_eq!(js_object_keys(Some(&json!("a😀"))), vec!["0", "1", "2"]);
    let entries = js_object_entries(Some(&json!("a😀")));
    assert_eq!(
        entries
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        vec!["0", "1", "2"]
    );
    let manifest = npm::manifest::parse_package_manifest("{\"dependencies\":\"a😀\"}").unwrap();
    let declared = npm::manifest::declared_dependencies(&manifest).unwrap();
    assert_eq!(
        declared
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["0", "1", "2"]
    );
}

#[test]
fn malformed_inputs_do_not_panic_or_hang() {
    let alphabet: Vec<char> = ":-[]{}\n\t\r '\"|>#\\éab01".chars().collect();
    let mut seed = 0x1234_5678_9abc_def0u64;
    for _ in 0..4000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let length = (seed % 64) as usize;
        let mut text = String::with_capacity(length);
        for _ in 0..length {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            text.push(alphabet[(seed as usize) % alphabet.len()]);
        }
        let _ = npm::lockfiles::index::parse_lock_contents(&[
            None,
            None,
            Some(text.clone()),
            None,
            None,
        ]);
        let _ = python::shared::parse_toml_document(&text);
        let _ = python::parse_notebook::parse_notebook(&text);
        let _ = mentions::usage_text("package.json", &text);
    }
    let deep_flow = format!(
        "packages:\n  foo@1.0.0:\n    dependencies: {}1{}\n",
        "[".repeat(600),
        "]".repeat(600)
    );
    let _ = npm::lockfiles::index::parse_lock_contents(&[None, None, Some(deep_flow), None, None]);
    let mut deep_block = String::from("packages:\n");
    for depth in 0..600 {
        deep_block.push_str(&" ".repeat(2 + depth * 2));
        deep_block.push_str("a:\n");
    }
    let _ = npm::lockfiles::index::parse_lock_contents(&[None, None, Some(deep_block), None, None]);
    let mut deep_alternating = String::from("packages:\n");
    for depth in 0..300 {
        let indent = 2 + depth * 4;
        deep_alternating.push_str(&" ".repeat(indent));
        deep_alternating.push_str("k:\n");
        deep_alternating.push_str(&" ".repeat(indent + 2));
        deep_alternating.push_str("- a: 1\n");
    }
    let _ = npm::lockfiles::index::parse_lock_contents(&[
        None,
        None,
        Some(deep_alternating),
        None,
        None,
    ]);
    let long_line = format!(
        "packages:\n  foo@1.0.0:\n    description: {}\n",
        "a".repeat(100_000)
    );
    let _ = npm::lockfiles::index::parse_lock_contents(&[None, None, Some(long_line), None, None]);
    let mut multiline = String::from("packages:\n  foo@1.0.0:\n    description: \"");
    for _ in 0..5_000 {
        multiline.push_str("a\n      ");
    }
    multiline.push_str("\"\n");
    let _ = npm::lockfiles::index::parse_lock_contents(&[None, None, Some(multiline), None, None]);
}

#[test]
fn python_ini_helpers_match_documented_forms() {
    use python::parse_ini::{IniFile, collect_ini_runtime, is_runtime_option, tox_python_versions};
    assert!(is_runtime_option(
        IniFile::SetupCfg,
        "options",
        Some("python_requires")
    ));
    assert!(!is_runtime_option(
        IniFile::SetupCfg,
        "tox",
        Some("envlist")
    ));
    assert!(is_runtime_option(IniFile::ToxIni, "tox", Some("env_list")));
    assert!(!is_runtime_option(IniFile::ToxIni, "tox", None));
    assert_eq!(
        tox_python_versions("py39, py{310,311}-lint, docs")
            .into_iter()
            .collect::<Vec<_>>(),
        vec!["3.9".to_owned(), "3.10".to_owned(), "3.11".to_owned()]
    );
    assert!(tox_python_versions("lint, docs").is_empty());
    let declarations = collect_ini_runtime(
        "setup.cfg",
        "[options]\npython_requires = >=3.8,\n    <3.13\n",
        IniFile::SetupCfg,
    )
    .unwrap();
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0].value, ">=3.8,,<3.13");
    assert_eq!(declarations[0].line, 2.0);
    let tox = collect_ini_runtime(
        "tox.ini",
        "[testenv]\nenvlist = py27\n[tox]\nenvlist =\n    py38\n    py312-lint  # comment\n",
        IniFile::ToxIni,
    )
    .unwrap();
    assert_eq!(
        tox.iter()
            .map(|declaration| (declaration.value.as_str(), declaration.line))
            .collect::<Vec<_>>(),
        vec![("3.8", 5.0), ("3.12", 6.0)]
    );
}

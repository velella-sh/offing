use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::source_usage::analyze_source_usage;
use offing::port::usage::masking::{MaskState, mask_code_line};
use offing::types::{SourceLanguage, SourceUsageContract, UsageMatcher};
use serde_json::json;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn mask_lines(language: SourceLanguage, lines: &[&str]) -> Vec<String> {
    let mut state = MaskState::default();
    lines
        .iter()
        .map(|line| mask_code_line(line, &language, &mut state))
        .collect()
}

fn kept(head: &str, masked_count: usize) -> String {
    format!("{head}{}", " ".repeat(masked_count))
}

fn masked(text: &str) -> String {
    " ".repeat(text.len())
}

#[test]
fn masks_ruby_lines_like_the_baseline() {
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["value = compute(1)", ""]),
        vec!["value = compute(1)", ""]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Ruby,
            &["gem = 1", "__END__", "data = 'text'"]
        ),
        vec![
            "gem = 1".to_owned(),
            masked("__END__"),
            masked("data = 'text'")
        ]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Ruby,
            &["text = <<EOS", "plain line", "EOS", "after = 1"]
        ),
        vec![
            kept("text = ", 5),
            masked("plain line"),
            masked("EOS"),
            "after = 1".to_owned()
        ]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Ruby,
            &["=begin", "comment", "=end", "code = 1"]
        ),
        vec![
            masked("=begin"),
            masked("comment"),
            masked("=end"),
            "code = 1".to_owned()
        ]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["a = %w[one two]", "b = 1"]),
        vec![kept("a = ", 11), "b = 1".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["a = %w[one", "two]", "b = 1"]),
        vec![kept("a = ", 6), masked("two]"), "b = 1".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["x = ?a", "y = ?\\n", "z = ?"]),
        vec![kept("x = ", 2), kept("y = ", 3), "z = ?".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["y = /ab+c/", "w = 1"]),
        vec![kept("y = ", 6), "w = 1".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["z = /oops", "w = 1"]),
        vec![kept("z = ", 5), "w = 1".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["a = 1 # note", "b = 4 / 2"]),
        vec![kept("a = 1 ", 6), "b = 4 / 2".to_owned()]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Ruby, &["a = 'unclosed", "b'; c = 2;"]),
        vec![kept("a = ", 9), format!("{}; c = 2;", masked("b'"))]
    );
}

#[test]
fn masks_php_swift_csharp_rust_python_and_java_lines_like_the_baseline() {
    assert_eq!(
        mask_lines(
            SourceLanguage::Php,
            &["$t = <<<EOT", "body", "EOT;", "x = 1;"]
        ),
        vec![
            kept("$t = ", 6),
            masked("body"),
            masked("EOT;"),
            "x = 1;".to_owned()
        ]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Php, &["#[Attr]", "$x = 1; # note"]),
        vec!["#[Attr]".to_owned(), kept("$x = 1; ", 6)]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Php, &["a = \"unclosed", "b\"; $c = 2;"]),
        vec![kept("a = ", 9), format!("{}; $c = 2;", masked("b\""))]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Swift,
            &["a = \"\"\"text", "still", "end\"\"\" more"]
        ),
        vec![
            kept("a = ", 7),
            masked("still"),
            format!("{} more", masked("end\"\"\""))
        ]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Swift,
            &["/* outer /* inner */ still */ x = 1", "y = 2"]
        ),
        vec![
            format!("{} x = 1", masked("/* outer /* inner */ still */")),
            "y = 2".to_owned()
        ]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Csharp, &["a = @\"unclosed", "b\"; c = 2;"]),
        vec![kept("a = ", 10), format!("{}; c = 2;", masked("b\""))]
    );
    assert_eq!(
        mask_lines(SourceLanguage::Rust, &["let a = 'c';", "let b = `raw`;"]),
        vec!["let a = 'c';".to_owned(), "let b = `raw`;".to_owned()]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Python,
            &["x = `not a string`  # note", "y = \"a\""]
        ),
        vec![kept("x = `not a string`  ", 6), kept("y = ", 3)]
    );
    assert_eq!(
        mask_lines(
            SourceLanguage::Java,
            &["int a = 1; /* open", "still open */ int b = 2;"]
        ),
        vec![
            kept("int a = 1; ", 7),
            format!("{}int b = 2;", masked("still open */ "))
        ]
    );
}

fn usage_for(source: &str) -> Vec<String> {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let root: PathBuf =
        std::env::temp_dir().join(format!("offing-import-forms-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("index.js"), source).unwrap();
    let contract = SourceUsageContract {
        id: "request".into(),
        matchers: vec![
            UsageMatcher::Import {
                language: SourceLanguage::Javascript,
                module: "request".into(),
            },
            UsageMatcher::Call {
                language: SourceLanguage::Javascript,
                module: "request".into(),
                targets: vec!["default".into(), "get".into()],
            },
        ],
    };
    let analyses = analyze_source_usage(
        &root.to_string_lossy(),
        &[contract],
        Some(&json!({"parser": false})),
    )
    .unwrap();
    let result = analyses[0]
        .usages
        .iter()
        .map(|usage| {
            let kind = match usage.kind {
                offing::types::SourceUsageKind::Import => "import",
                offing::types::SourceUsageKind::Call => "call",
                offing::types::SourceUsageKind::ConfigKey => "config-key",
                offing::types::SourceUsageKind::Symbol => "symbol",
            };
            format!(
                "{kind} {}:{}",
                usage.location.line.unwrap_or(0.0) as i64,
                usage.location.column.unwrap_or(0.0) as i64
            )
        })
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    result
}

#[test]
fn reads_the_baseline_javascript_import_forms_through_the_regex_scanner() {
    assert_eq!(
        usage_for("import legacy from \"request\";\nlegacy(url);\n"),
        vec!["import 1:21", "call 2:1"]
    );
    assert_eq!(usage_for("import \"request\";\n"), vec!["import 1:9"]);
    assert_eq!(
        usage_for("const rq = require(\"request\");\nrq(url);\nrq.get(url);\n"),
        vec!["import 1:21", "call 2:1", "call 3:1"]
    );
    assert_eq!(
        usage_for("const { get: fetch } = require(\"request\");\nfetch(url);\n"),
        vec!["import 1:33", "call 2:1"]
    );
    assert_eq!(
        usage_for("const mod = await import(\"request\");\nmod.get(url);\n"),
        vec!["import 1:27"]
    );
}

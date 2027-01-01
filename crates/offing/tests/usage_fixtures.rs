use std::path::Path;

use offing::port::source_usage::analyze_source_usage;
use offing::types::{
    SourceLanguage, SourceUsage, SourceUsageContract, SourceUsageKind, UsageMatcher,
};
use serde_json::json;

fn fixtures() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/usage")
        .to_string_lossy()
        .into_owned()
}

fn describe(usages: &[SourceUsage]) -> Vec<String> {
    usages
        .iter()
        .map(|usage| {
            format!(
                "{} {}:{}:{} {} | {}",
                match usage.kind {
                    SourceUsageKind::Import => "import",
                    SourceUsageKind::Call => "call",
                    SourceUsageKind::ConfigKey => "config-key",
                    SourceUsageKind::Symbol => "symbol",
                },
                usage.location.path,
                usage.location.line.unwrap_or(0.0) as i64,
                usage.location.column.unwrap_or(0.0) as i64,
                usage.symbol,
                usage.excerpt
            )
        })
        .collect()
}

#[test]
fn own_fixtures_prove_utf16_offsets_and_language_negative_cases() {
    let root = fixtures();
    let contracts = vec![
        SourceUsageContract {
            id: "request".into(),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Typescript,
                    module: "request".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Typescript,
                    module: "request".into(),
                    targets: vec!["default".into(), "get".into(), "post".into()],
                },
            ],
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
                    targets: vec!["get".into()],
                },
            ],
        },
        SourceUsageContract {
            id: "storage".into(),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Csharp,
                    module: "Acme.Storage".into(),
                },
                UsageMatcher::Call {
                    language: SourceLanguage::Csharp,
                    module: "Acme.Storage".into(),
                    targets: vec!["Account.Parse".into()],
                },
            ],
        },
    ];
    let analyses = analyze_source_usage(&root, &contracts, None).unwrap();
    assert_eq!(
        describe(&analyses[0].usages),
        vec![
            "import multi.mts:1:22 request | export { get } from \"request\";",
            "import unicode.ts:1:48 request | const label = \"héllo 😀\"; import request from \"request\";",
            "call unicode.ts:2:1 request.get | request.get(label);",
            "call unicode.ts:3:1 request.post | request",
        ]
    );
    assert!(analyses[1].usages.is_empty());
    assert!(analyses[2].usages.is_empty());

    // Parser fallback keeps the single-line regex hits and still respects generic exclusions.
    let regex = analyze_source_usage(&root, &contracts, Some(&json!({"parser": false}))).unwrap();
    assert!(
        regex[0]
            .usages
            .iter()
            .all(|usage| usage.location.path != "multi.mts")
    );
    assert!(
        regex[0]
            .usages
            .iter()
            .any(|usage| usage.location.path == "unicode.ts"
                && usage.kind == SourceUsageKind::Import)
    );
    assert!(regex[1].usages.is_empty());
    assert!(regex[2].usages.is_empty());
}

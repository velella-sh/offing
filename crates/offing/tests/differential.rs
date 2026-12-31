use offing::differential::{Outcome, replay};
use serde_json::{Value, json};

const SMOKE: &str = include_str!("../../../rust/module-cases/scaffold.json");

fn scaffold_adapter(input: &Value) -> Result<Outcome, String> {
    match input.as_str() {
        Some("version") => Ok(Outcome::Value {
            value: json!(env!("CARGO_PKG_VERSION")),
        }),
        Some("undefined") => Ok(Outcome::Undefined),
        Some("invalid") => Ok(Outcome::Error {
            name: "TypeError".into(),
            message: "unknown harness smoke operation".into(),
            code: Some("SMOKE_INPUT".into()),
        }),
        _ => Err("unexpected test fixture input".into()),
    }
}

#[test]
fn replays_the_typescript_smoke_recording() {
    replay(SMOKE, scaffold_adapter).unwrap();
}

#[test]
fn reports_mismatches_and_adapter_errors_by_case_id() {
    let mismatches = replay(SMOKE, |input| match input.as_str() {
        Some("invalid") => Err("smoke adapter unavailable".into()),
        _ => Ok(Outcome::Undefined),
    })
    .unwrap_err();
    assert!(mismatches.contains("pinned-module: expected"));
    assert!(mismatches.contains("thrown-error: adapter error: smoke adapter unavailable"));
    assert!(!mismatches.contains("undefined:"));
}

#[test]
fn rejects_empty_and_duplicate_recordings_before_running_the_adapter() {
    let mut corpus: Value = serde_json::from_str(SMOKE).unwrap();
    let mut cases = corpus["cases"].as_array().unwrap().clone();
    cases.push(cases[0].clone());
    for invalid in [json!([]), json!(cases)] {
        corpus["cases"] = invalid;
        let failure = replay(&corpus.to_string(), |_| panic!("invalid corpus ran")).unwrap_err();
        assert!(failure.contains("nonempty") || failure.contains("duplicate"));
    }
}

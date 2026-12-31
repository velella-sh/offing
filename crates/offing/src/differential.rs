//! Replays module-level TypeScript fixtures from `rust/record-module.mjs`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

const BASELINE: &str = "52da4272b3bb7ca75d0ce2c981af70c2c40c07d2";

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Outcome {
    Value {
        value: Value,
    },
    Undefined,
    Error {
        name: String,
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
}

#[derive(Deserialize)]
struct Corpus {
    schema: u32,
    baseline: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    input: Value,
    expected: Outcome,
}

/// Compares every case and returns all mismatches with their case IDs.
/// The adapter returns errors from its own wiring separately from product outcomes.
pub fn replay(
    json: &str,
    mut run: impl FnMut(&Value) -> Result<Outcome, String>,
) -> Result<(), String> {
    let corpus: Corpus = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if corpus.schema != 1 || corpus.baseline != BASELINE || corpus.cases.is_empty() {
        return Err("expected a nonempty v0.1.9 corpus with schema 1".into());
    }
    let mut ids = HashSet::new();
    for case in &corpus.cases {
        if case.id.trim().is_empty() || !ids.insert(&case.id) {
            return Err(format!("invalid or duplicate case ID {:?}", case.id));
        }
    }

    let mut mismatches = Vec::new();
    for Case {
        id,
        input,
        expected,
    } in corpus.cases
    {
        match run(&input) {
            Ok(actual) if expected == actual => {}
            Ok(actual) => mismatches.push(format!("{id}: expected {expected:?}, got {actual:?}")),
            Err(error) => mismatches.push(format!("{id}: adapter error: {error}")),
        }
    }
    if mismatches.is_empty() {
        Ok(())
    } else {
        Err(mismatches.join("\n"))
    }
}

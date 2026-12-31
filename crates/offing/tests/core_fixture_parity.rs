use std::path::PathBuf;

use offing::differential::{Outcome, replay};
use offing::port::detectors::rust::toml_lines::read_toml_lines;
use offing::port::jsonc::strip_jsonc;
use offing::port::version_files::mise::parse_mise_pins;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const RECORDING: &str = include_str!("../../../rust/module-cases/core-fixtures.json");

fn source(input: &Value) -> Result<String, String> {
    let path = input
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| "input `path` must be a string".to_owned())?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).map_err(|error| error.to_string())
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input `op` must be a string".to_owned())?;
    let source = source(input)?;
    match op {
        "jsonc.hash" => {
            let stripped = strip_jsonc(&source).map_err(|error| error.message)?;
            let digest = Sha256::digest(stripped.as_bytes());
            Ok(Outcome::Value {
                value: json!({
                    "sha256": format!("{digest:x}"),
                    "length": stripped.encode_utf16().count(),
                }),
            })
        }
        "tomlLines" => {
            let lines = read_toml_lines(&source).map_err(|error| error.message)?;
            match lines {
                Some(lines) => Ok(Outcome::Value {
                    value: serde_json::to_value(lines).map_err(|error| error.to_string())?,
                }),
                None => Ok(Outcome::Undefined),
            }
        }
        "mise" => Ok(Outcome::Value {
            value: serde_json::to_value(parse_mise_pins(&source).map_err(|error| error.message)?)
                .map_err(|error| error.to_string())?,
        }),
        _ => Err(format!("unknown fixture adapter op: {op}")),
    }
}

#[test]
fn replays_core_jsonc_toml_and_mise_fixtures() {
    replay(RECORDING, adapter).unwrap();
}

#[test]
fn covers_the_existing_fixture_set() {
    let recording: Value = serde_json::from_str(RECORDING).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let count = |op: &str| {
        cases
            .iter()
            .filter(|case| case["input"]["op"].as_str() == Some(op))
            .count()
    };
    assert_eq!(count("jsonc.hash"), 600);
    assert_eq!(count("tomlLines"), 61);
    assert_eq!(count("mise"), 6);
}

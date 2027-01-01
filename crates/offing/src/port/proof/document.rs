//! Port of `src/proof/document.ts`.

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::port::campaign::document::schema::{SchemaSet, first_error};
use crate::port::required::{CoreResult, JsError};

const PROOF_SCHEMA: &str = include_str!("../../../../../schemas/proof.v1.schema.json");
const VERIFY_SCHEMA: &str = include_str!("../../../../../schemas/verify-result.v1.schema.json");
const TEST_RUN_SCHEMA: &str = include_str!("../../../../../schemas/test-run.v1.schema.json");
const AGENT_RUN_SCHEMA: &str = include_str!("../../../../../schemas/agent-run.v1.schema.json");
const AUTOPILOT_RUN_SCHEMA: &str =
    include_str!("../../../../../schemas/autopilot-run.v1.schema.json");

pub const PROOF_FILE: &str = "offing-proof.json";
pub const MAX_PROOF_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_LOG_BYTES: usize = 32 * 1024 * 1024;

pub fn digest(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data.as_ref()))
}

pub fn log_name(sha256: &str) -> String {
    format!("offing-log-{sha256}.txt")
}

pub fn invalid(message: impl Into<String>) -> JsError {
    JsError::new("OffingError", message).with_code("invalid-input")
}

pub fn mismatch(message: impl Into<String>) -> JsError {
    JsError::new("OffingError", message).with_code("policy-failed")
}

fn schemas() -> SchemaSet {
    SchemaSet::new(&[
        ("proof", PROOF_SCHEMA),
        ("verify-result", VERIFY_SCHEMA),
        ("test-run", TEST_RUN_SCHEMA),
        ("agent-run", AGENT_RUN_SCHEMA),
        ("autopilot-run", AUTOPILOT_RUN_SCHEMA),
    ])
}

fn validate(stem: &str, value: &Value) -> CoreResult<Value> {
    let schemas = schemas();
    let root = schemas
        .root(stem)
        .ok_or_else(|| JsError::error("Expected packaged evidence schema."))?;
    if let Some(issue) = first_error(&schemas, root, value, false) {
        return Err(invalid(format!(
            "Invalid {stem} schema ({}).",
            issue.keyword
        )));
    }
    Ok(value.clone())
}

pub fn checked_proof(value: &Value) -> CoreResult<Value> {
    validate("proof", value)
}

pub fn checked_autopilot_run(value: &Value) -> CoreResult<Value> {
    validate("autopilot-run", value)
}

pub fn checked_verify_result(value: &Value) -> CoreResult<Value> {
    validate("verify-result", value)
}

pub fn checked_test_run(value: &Value) -> CoreResult<Value> {
    validate("test-run", value)
}

fn command_evidence(command: &Value) -> bool {
    let status = command.get("status").and_then(Value::as_str).unwrap_or("");
    let exit_code = command.get("exitCode");
    let log_sha = command.get("logSha256");
    match status {
        "passed" => {
            exit_code.and_then(Value::as_f64) == Some(0.0)
                && log_sha.is_some_and(|value| !value.is_null())
        }
        "failed" => log_sha.is_some_and(|value| !value.is_null()),
        _ => exit_code == Some(&Value::Null) && log_sha == Some(&Value::Null),
    }
}

/// ```typescript
/// checkSummary({ range, verify }: Proof): void
/// ```
pub fn check_summary(proof: &Value) -> CoreResult<()> {
    let range = proof.get("range").unwrap_or(&Value::Null);
    let verify = proof.get("verify").unwrap_or(&Value::Null);
    let before_commit = verify.get("before").and_then(|before| before.get("commit"));
    let after_commit = verify.get("after").and_then(|after| after.get("commit"));
    if before_commit != range.get("base") || after_commit != range.get("head") {
        return Err(mismatch(
            "Proof commit range does not match its scan identities.",
        ));
    }
    for kind in ["resolved", "remaining", "introduced"] {
        let count = verify
            .get("counts")
            .and_then(|counts| counts.get(kind))
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        let length = verify
            .get(kind)
            .and_then(Value::as_array)
            .map_or(f64::NAN, |items| items.len() as f64);
        if count != length {
            return Err(mismatch(format!(
                "Verification count disagrees with its {kind} findings."
            )));
        }
    }
    let commands = verify
        .get("commands")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, command) in commands.iter().enumerate() {
        if !command_evidence(command) {
            return Err(mismatch(format!(
                "Inconsistent evidence for verification command {}.",
                index + 1
            )));
        }
    }
    let remaining = verify
        .get("remaining")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let introduced = verify
        .get("introduced")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let command_failed = commands
        .iter()
        .any(|command| command.get("status").and_then(Value::as_str) == Some("failed"));
    let verdict = if remaining > 0 || introduced > 0 || command_failed {
        "failed"
    } else {
        "passed"
    };
    if verify.get("verdict").and_then(Value::as_str) != Some(verdict) {
        return Err(mismatch(
            "Verification verdict disagrees with its findings.",
        ));
    }
    Ok(())
}

/// ```typescript
/// logEvidence(proof: Proof): Array<{ sha256: string; label: string }>
/// ```
pub fn log_evidence(proof: &Value) -> CoreResult<Vec<(String, String)>> {
    let mut logs = Vec::new();
    let test_runs = proof
        .get("testRuns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (run_index, run) in test_runs.iter().enumerate() {
        let attempts = run
            .get("attempts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (attempt_index, attempt) in attempts.iter().enumerate() {
            for stream in ["stdout", "stderr"] {
                let label = format!(
                    "test run {} attempt {} {stream}",
                    run_index + 1,
                    attempt_index + 1
                );
                let log = attempt
                    .get("logs")
                    .and_then(|logs| logs.get(stream))
                    .cloned()
                    .unwrap_or(Value::Null);
                let tail = log.get("tail").and_then(Value::as_str).unwrap_or("");
                if !tail.is_empty() {
                    return Err(invalid(format!("Expected an empty log tail for {label}.")));
                }
                let sha256 = log
                    .get("sha256")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                logs.push((sha256, label));
            }
        }
    }
    let commands = proof
        .get("verify")
        .and_then(|verify| verify.get("commands"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, command) in commands.iter().enumerate() {
        if let Some(sha256) = command.get("logSha256").and_then(Value::as_str)
            && !sha256.is_empty()
        {
            logs.push((
                sha256.to_owned(),
                format!("verification command {}", index + 1),
            ));
        }
    }
    Ok(logs)
}

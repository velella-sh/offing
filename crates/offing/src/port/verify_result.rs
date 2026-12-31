//! Port of `src/verify-result.ts`.

use std::cmp::Ordering;
use std::process::Command;

use serde_json::{Map, Value};
use velella_ebb::validate::js::stringify;

use crate::port::required::{CoreResult, js_trim};
use crate::port::version::VERSION;
use crate::types::{ScanIdentity, ScanResult};

pub const VERIFY_RESULT_SCHEMA: &str = "offing.verify-result.v1";
pub const VERIFY_RESULT_ARTIFACT: &str = "offing-verify-result.json";
pub const VERIFY_RESULT_INLINE_BYTES: usize = 48 * 1024;
pub const VERIFY_RESULT_MARKER: &str = "<!-- offing-verify-result:v1 -->";

fn js_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(left: &str, right: &str) -> CoreResult<f64> {
    Ok(match js_cmp(left, right) {
        Ordering::Less => -1.0,
        Ordering::Equal => 0.0,
        Ordering::Greater => 1.0,
    })
}

fn is_commit_text(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() == 40 || bytes.len() == 64)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

/// ```typescript
/// isGitCommit(value: unknown): value is string
/// ```
pub fn is_git_commit(value: &Value) -> CoreResult<bool> {
    Ok(value.as_str().is_some_and(is_commit_text))
}

fn trim_js(text: &str) -> &str {
    js_trim(text)
}

/// ```typescript
/// identifyScan(scan: ScanResult): Promise<ScanResult>
/// ```
pub fn identify_scan(scan: &ScanResult) -> CoreResult<ScanResult> {
    // shortcut: no wall-clock timeout on the git child; rev-parse is local and bounded in practice.
    let commit = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD^{commit}"])
        .current_dir(&scan.root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            let text = String::from_utf8_lossy(&output.stdout).into_owned();
            let trimmed = trim_js(&text).to_owned();
            is_commit_text(&trimmed).then_some(trimmed)
        });
    let mut identified = scan.clone();
    identified.identity = Some(ScanIdentity {
        commit,
        offing_version: Some(VERSION.to_owned()),
    });
    Ok(identified)
}

/// ```typescript
/// identity(scan: ScanResult): VerifyScanIdentity
/// ```
pub fn identity(scan: &ScanResult) -> CoreResult<Value> {
    let commit = scan
        .identity
        .as_ref()
        .and_then(|identity| identity.commit.clone())
        .map_or(Value::Null, Value::String);
    let offing_version = scan
        .identity
        .as_ref()
        .and_then(|identity| identity.offing_version.clone())
        .map_or(Value::Null, Value::String);
    let ebb_data_version = scan
        .data
        .as_ref()
        .map(|data| data.version.as_str())
        .filter(|version| !version.is_empty())
        .map_or(Value::Null, |version| Value::String(version.to_owned()));
    Ok(Value::Object(Map::from_iter([
        ("commit".into(), commit),
        ("offingVersion".into(), offing_version),
        ("ebbDataVersion".into(), ebb_data_version),
    ])))
}

/// ```typescript
/// sorted(findings: readonly ReceiptFinding[]): ReceiptFinding[]
/// ```
pub fn sorted(findings: &[Value]) -> CoreResult<Vec<Value>> {
    let mut sorted = findings.to_vec();
    sorted.sort_by(|left, right| {
        let left_id = left.get("id").and_then(Value::as_str).unwrap_or("");
        let right_id = right.get("id").and_then(Value::as_str).unwrap_or("");
        js_cmp(left_id, right_id)
    });
    Ok(sorted)
}

fn zero(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64) == Some(0.0)
}

/// ```typescript
/// buildVerifyResult(receipt: Receipt, before: ScanResult, after: ScanResult): VerifyResult
/// ```
pub fn build_verify_result(
    receipt: &Value,
    before: &ScanResult,
    after: &ScanResult,
) -> CoreResult<Value> {
    let counts = receipt.get("counts").cloned().unwrap_or(Value::Null);
    let resolved = receipt
        .get("resolved")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let remaining = receipt
        .get("remaining")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let introduced = receipt
        .get("introduced")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let verdict_passed = zero(counts.get("remaining")) && zero(counts.get("introduced"));

    let mut commands: Vec<Value> = receipt
        .get("commands")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    commands.sort_by(|left, right| {
        let left_command = left.get("command").and_then(Value::as_str).unwrap_or("");
        let right_command = right.get("command").and_then(Value::as_str).unwrap_or("");
        js_cmp(left_command, right_command)
    });
    let commands: Vec<Value> = commands
        .into_iter()
        .map(|entry| {
            let mut command = Map::new();
            if let Some(value) = entry.get("command") {
                command.insert("command".into(), value.clone());
            }
            if let Some(value) = entry.get("purpose") {
                command.insert("purpose".into(), value.clone());
            }
            command.insert("status".into(), Value::String("not-run".into()));
            command.insert("exitCode".into(), Value::Null);
            command.insert("logSha256".into(), Value::Null);
            Value::Object(command)
        })
        .collect();

    Ok(Value::Object(Map::from_iter([
        (
            "schemaVersion".into(),
            Value::String(VERIFY_RESULT_SCHEMA.into()),
        ),
        ("before".into(), identity(before)?),
        ("after".into(), identity(after)?),
        ("counts".into(), counts),
        ("resolved".into(), Value::Array(sorted(&resolved)?)),
        ("remaining".into(), Value::Array(sorted(&remaining)?)),
        ("introduced".into(), Value::Array(sorted(&introduced)?)),
        (
            "verdict".into(),
            Value::String(if verdict_passed { "passed" } else { "failed" }.into()),
        ),
        ("commands".into(), Value::Array(commands)),
    ])))
}

/// ```typescript
/// renderVerifyResultArtifactBlock(): string
/// ```
pub fn render_verify_result_artifact_block() -> CoreResult<String> {
    Ok(format!(
        "{VERIFY_RESULT_MARKER}\nArtifact: `{VERIFY_RESULT_ARTIFACT}`\n"
    ))
}

/// ```typescript
/// renderVerifyResultBlock(result: VerifyResult): string
/// ```
pub fn render_verify_result_block(result: &Value) -> CoreResult<String> {
    let json = stringify(result, 2);
    let fenced = format!("```json\n{json}\n```");
    if fenced.len() > VERIFY_RESULT_INLINE_BYTES {
        return render_verify_result_artifact_block();
    }
    Ok(format!("{VERIFY_RESULT_MARKER}\n{fenced}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn commits_and_blocks_follow_the_contract() {
        assert!(is_git_commit(&json!("a".repeat(40))).unwrap());
        assert!(!is_git_commit(&json!("A".repeat(40))).unwrap());
        assert_eq!(compare("a", "b").unwrap(), -1.0);
        assert!(render_verify_result_artifact_block().unwrap().starts_with(
            "<!-- offing-verify-result:v1 -->\nArtifact: `offing-verify-result.json`\n"
        ));
        let big = json!({"x": "پ".repeat(26_000)});
        assert_eq!(
            render_verify_result_block(&big).unwrap(),
            render_verify_result_artifact_block().unwrap()
        );
    }
}

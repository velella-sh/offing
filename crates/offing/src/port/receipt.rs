//! Port of `src/receipt.ts`.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::port::collation::locale_compare;
use crate::port::required::{CoreResult, JsError};
use crate::types::{Finding, ScanResult};

pub const RECEIPT_SCHEMA: &str = "offing.receipt.v1";

/// ```typescript
/// toReceiptFinding(finding: Finding): ReceiptFinding
/// ```
pub fn to_receipt_finding(finding: &Finding) -> CoreResult<Value> {
    let mut output = Map::new();
    output.insert("id".into(), Value::String(finding.id.clone()));
    output.insert("rule".into(), Value::String(finding.rule_id.clone()));
    output.insert("title".into(), Value::String(finding.title.clone()));
    output.insert(
        "severity".into(),
        serde_json::to_value(finding.severity)
            .map_err(|error| JsError::error(error.to_string()))?,
    );
    output.insert("path".into(), Value::String(finding.location.path.clone()));
    if let Some(line) = finding.location.line {
        output.insert("line".into(), velella_ebb::validate::js::number(line));
    }
    Ok(Value::Object(output))
}

/// ```typescript
/// byId(left: ReceiptFinding, right: ReceiptFinding): number
/// ```
pub fn by_id(left: &Value, right: &Value) -> CoreResult<f64> {
    let left_id = left.get("id").and_then(Value::as_str).unwrap_or("");
    let right_id = right.get("id").and_then(Value::as_str).unwrap_or("");
    Ok(match locale_compare(left_id, right_id) {
        std::cmp::Ordering::Less => -1.0,
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Greater => 1.0,
    })
}

fn record_data(scanned: Option<&Value>, override_value: Option<&Value>) -> Value {
    match override_value {
        Some(value) => value.clone(),
        None => scanned.cloned().unwrap_or(Value::Null),
    }
}

struct Comparison {
    resolved: Vec<Finding>,
    remaining: Vec<Finding>,
    introduced: Vec<Finding>,
    commands: Vec<Value>,
}

fn verify_fix(before: &ScanResult, after: &ScanResult) -> Comparison {
    // Mirror of `src/fix/verify.ts` until the Fix package wires the shared seam.
    let previous: HashSet<&str> = before.findings.iter().map(|f| f.id.as_str()).collect();
    let current: HashSet<&str> = after.findings.iter().map(|f| f.id.as_str()).collect();
    let resolved: Vec<Finding> = before
        .findings
        .iter()
        .filter(|finding| !current.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let remaining: Vec<Finding> = after
        .findings
        .iter()
        .filter(|finding| previous.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let introduced: Vec<Finding> = after
        .findings
        .iter()
        .filter(|finding| !previous.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let mut commands: Vec<Value> = Vec::new();
    let mut seen = HashSet::new();
    for finding in resolved.iter().chain(&remaining).chain(&introduced) {
        if let Some(migration) = &finding.migration {
            for command in &migration.verification {
                if seen.insert(command.command.clone()) {
                    commands.push(serde_json::json!({
                        "command": command.command,
                        "purpose": command.purpose,
                    }));
                }
            }
        }
    }
    Comparison {
        resolved,
        remaining,
        introduced,
        commands,
    }
}

/// ```typescript
/// buildReceipt(before: ScanResult, after: ScanResult, options: BuildReceiptOptions = {}): Receipt
/// ```
pub fn build_receipt(
    before: &ScanResult,
    after: &ScanResult,
    options: Option<&Value>,
) -> CoreResult<Value> {
    let comparison = verify_fix(before, after);
    let mut resolved: Vec<Value> = comparison
        .resolved
        .iter()
        .map(to_receipt_finding)
        .collect::<CoreResult<Vec<_>>>()?;
    let mut remaining: Vec<Value> = comparison
        .remaining
        .iter()
        .map(to_receipt_finding)
        .collect::<CoreResult<Vec<_>>>()?;
    let mut introduced: Vec<Value> = comparison
        .introduced
        .iter()
        .map(to_receipt_finding)
        .collect::<CoreResult<Vec<_>>>()?;
    resolved.sort_by(|left, right| {
        locale_compare(
            left.get("id").and_then(Value::as_str).unwrap_or(""),
            right.get("id").and_then(Value::as_str).unwrap_or(""),
        )
    });
    remaining.sort_by(|left, right| {
        locale_compare(
            left.get("id").and_then(Value::as_str).unwrap_or(""),
            right.get("id").and_then(Value::as_str).unwrap_or(""),
        )
    });
    introduced.sort_by(|left, right| {
        locale_compare(
            left.get("id").and_then(Value::as_str).unwrap_or(""),
            right.get("id").and_then(Value::as_str).unwrap_or(""),
        )
    });
    let mut commands = comparison.commands;
    commands.sort_by(|left, right| {
        let left_command = left.get("command").and_then(Value::as_str).unwrap_or("");
        let right_command = right.get("command").and_then(Value::as_str).unwrap_or("");
        locale_compare(left_command, right_command).then_with(|| {
            locale_compare(
                left.get("purpose").and_then(Value::as_str).unwrap_or(""),
                right.get("purpose").and_then(Value::as_str).unwrap_or(""),
            )
        })
    });
    let before_scanned =
        serde_json::to_value(&before.data).map_err(|error| JsError::error(error.to_string()))?;
    let after_scanned =
        serde_json::to_value(&after.data).map_err(|error| JsError::error(error.to_string()))?;
    let option_data = options.and_then(|options| options.get("data"));
    let before_data = record_data(
        Some(&before_scanned),
        option_data.and_then(|data| data.get("before")),
    );
    let after_data = record_data(
        Some(&after_scanned),
        option_data.and_then(|data| data.get("after")),
    );
    Ok(serde_json::json!({
        "schema": RECEIPT_SCHEMA,
        "counts": {
            "resolved": resolved.len(),
            "remaining": remaining.len(),
            "introduced": introduced.len(),
        },
        "resolved": resolved,
        "remaining": remaining,
        "introduced": introduced,
        "commands": commands,
        "data": {
            "before": before_data,
            "after": after_data,
        },
    }))
}

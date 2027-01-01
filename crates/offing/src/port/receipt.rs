//! Port of `src/receipt.ts`.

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

/// The result of the deferred `src/fix/verify.ts` `verifyFix` boundary.
#[derive(Clone, Debug, Default)]
pub struct FixVerification {
    pub resolved: Vec<Finding>,
    pub remaining: Vec<Finding>,
    pub introduced: Vec<Finding>,
    pub commands: Vec<Value>,
}

/// Deferred seam: the Fix package owns `src/fix/verify.ts`.
pub fn deferred_verify_fix(
    _before: &ScanResult,
    _after: &ScanResult,
) -> CoreResult<FixVerification> {
    Err(JsError::error(
        "deferred: src/fix/verify.ts verifyFix is not wired yet",
    ))
}

/// ```typescript
/// buildReceipt(before: ScanResult, after: ScanResult, options: BuildReceiptOptions = {}): Receipt
/// ```
pub fn build_receipt(
    before: &ScanResult,
    after: &ScanResult,
    options: Option<&Value>,
) -> CoreResult<Value> {
    build_receipt_with(before, after, options, deferred_verify_fix)
}

/// Builds a receipt using the injected or recorded `verifyFix` boundary answer.
pub fn build_receipt_with<F>(
    before: &ScanResult,
    after: &ScanResult,
    options: Option<&Value>,
    verify_fix: F,
) -> CoreResult<Value>
where
    F: FnOnce(&ScanResult, &ScanResult) -> CoreResult<FixVerification>,
{
    let comparison = verify_fix(before, after)?;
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

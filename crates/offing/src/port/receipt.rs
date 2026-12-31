//! Scaffold for `src/receipt.ts`.

const SOURCE: &str = "src/receipt.ts";

/// ```typescript
/// toReceiptFinding(finding: Finding): ReceiptFinding
/// ```
pub fn to_receipt_finding(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toReceiptFinding")
}

/// ```typescript
/// byId(left: ReceiptFinding, right: ReceiptFinding): number
/// ```
pub fn by_id(_left_1: &serde_json::Value, _right_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "byId")
}

/// ```typescript
/// record(scanned: DataInfo | undefined, override: DataInfo | null | undefined): DataInfo | null
/// ```
pub fn record(
    _scanned_1: Option<&crate::types::DataInfo>,
    _ts_override_2: Option<&crate::types::DataInfo>,
) -> crate::StubResult<Option<crate::types::DataInfo>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// buildReceipt(before: ScanResult, after: ScanResult, options: BuildReceiptOptions = {}): Receipt
/// ```
pub fn build_receipt(
    _before_1: &crate::types::ScanResult,
    _after_2: &crate::types::ScanResult,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildReceipt")
}

/// ```typescript
/// callback_74_5(left, right)
/// ```
pub fn build_receipt_callback_74_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_5")
}

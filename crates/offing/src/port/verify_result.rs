//! Scaffold for `src/verify-result.ts`.

const SOURCE: &str = "src/verify-result.ts";

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// isGitCommit(value: unknown): value is string
/// ```
pub fn is_git_commit(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isGitCommit")
}

/// ```typescript
/// identifyScan(scan: ScanResult): Promise<ScanResult>
/// ```
pub fn identify_scan(
    _scan_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "identifyScan")
}

/// ```typescript
/// callback_51_5({ stdout })
/// ```
pub fn identify_scan_callback_51_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_5")
}

/// ```typescript
/// callback_52_5()
/// ```
pub fn identify_scan_callback_52_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_5")
}

/// ```typescript
/// identity(scan: ScanResult): VerifyScanIdentity
/// ```
pub fn identity(_scan_1: &crate::types::ScanResult) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "identity")
}

/// ```typescript
/// sorted(findings: readonly ReceiptFinding[]): ReceiptFinding[]
/// ```
pub fn sorted(_findings_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sorted")
}

/// ```typescript
/// callback_66_29(left, right)
/// ```
pub fn sorted_callback_66_29(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_29")
}

/// ```typescript
/// buildVerifyResult(receipt: Receipt, before: ScanResult, after: ScanResult): VerifyResult
/// ```
pub fn build_verify_result(
    _receipt_1: &serde_json::Value,
    _before_2: &crate::types::ScanResult,
    _after_3: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildVerifyResult")
}

/// ```typescript
/// callback_81_13(left, right)
/// ```
pub fn build_verify_result_callback_81_13(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_13")
}

/// ```typescript
/// callback_82_12({ command, purpose })
/// ```
pub fn build_verify_result_callback_82_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_12")
}

/// ```typescript
/// renderVerifyResultArtifactBlock(): string
/// ```
pub fn render_verify_result_artifact_block() -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderVerifyResultArtifactBlock")
}

/// ```typescript
/// renderVerifyResultBlock(result: VerifyResult): string
/// ```
pub fn render_verify_result_block(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderVerifyResultBlock")
}

//! Scaffold for `src/fix/verify.ts`.

const SOURCE: &str = "src/fix/verify.ts";

/// ```typescript
/// verifyFix(before: ScanResult, after: ScanResult): FixVerification
/// ```
pub fn verify_fix(
    _before_1: &crate::types::ScanResult,
    _after_2: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyFix")
}

/// ```typescript
/// callback_15_48(finding)
/// ```
pub fn verify_fix_callback_15_48(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_48")
}

/// ```typescript
/// callback_16_46(finding)
/// ```
pub fn verify_fix_callback_16_46(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_46")
}

/// ```typescript
/// callback_17_43(finding)
/// ```
pub fn verify_fix_callback_17_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_43")
}

/// ```typescript
/// callback_18_43(finding)
/// ```
pub fn verify_fix_callback_18_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_43")
}

/// ```typescript
/// callback_19_44(finding)
/// ```
pub fn verify_fix_callback_19_44(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_44")
}

/// ```typescript
/// callback_24_26(candidate)
/// ```
pub fn verify_fix_callback_24_26(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_26")
}

/// ```typescript
/// renderVerification(verification: FixVerification): string
/// ```
pub fn render_verification(_verification_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderVerification")
}

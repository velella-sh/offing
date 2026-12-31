//! Scaffold for `src/reporters/codequality.ts`.

const SOURCE: &str = "src/reporters/codequality.ts";

/// ```typescript
/// renderCodeQuality(result: ScanResult): string
/// ```
pub fn render_code_quality(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCodeQuality")
}

/// ```typescript
/// callback_21_62(finding)
/// ```
pub fn render_code_quality_callback_21_62(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_62")
}

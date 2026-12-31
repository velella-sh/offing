//! Scaffold for `src/reporters/rdjson.ts`.

const SOURCE: &str = "src/reporters/rdjson.ts";

/// ```typescript
/// renderRdjson(result: ScanResult): string
/// ```
pub fn render_rdjson(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRdjson")
}

/// ```typescript
/// callback_18_67(finding)
/// ```
pub fn render_rdjson_callback_18_67(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_67")
}

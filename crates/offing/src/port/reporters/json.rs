//! Scaffold for `src/reporters/json.ts`.

const SOURCE: &str = "src/reporters/json.ts";

/// ```typescript
/// renderJson(result: ScanResult): string
/// ```
pub fn render_json(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderJson")
}

/// ```typescript
/// render(result)
/// ```
pub fn render(_result_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "render")
}

//! Scaffold for `src/reporters/compact.ts`.

const SOURCE: &str = "src/reporters/compact.ts";

/// ```typescript
/// renderCompact(result: ScanResult, options: ReporterOptions = {}): string
/// ```
pub fn render_compact(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCompact")
}

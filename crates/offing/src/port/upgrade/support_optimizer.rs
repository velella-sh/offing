//! Scaffold for `src/upgrade/support-optimizer.ts`.

const SOURCE: &str = "src/upgrade/support-optimizer.ts";

/// ```typescript
/// requireQuery(options: SupportOptimizerOptions): void
/// ```
pub fn require_query(_options_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "requireQuery")
}

/// ```typescript
/// resolveQuery(options: SupportOptimizerOptions)
/// ```
pub fn resolve_query(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveQuery")
}

/// ```typescript
/// optimizeSupport(options: SupportOptimizerOptions): SupportOptimizerResult
/// ```
pub fn optimize_support(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "optimizeSupport")
}

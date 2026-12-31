//! Scaffold for `src/fix/codemods/action-runtime.ts`.

const SOURCE: &str = "src/fix/codemods/action-runtime.ts";

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

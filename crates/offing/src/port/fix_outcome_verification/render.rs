//! Scaffold for `src/fix-outcome-verification/render.ts`.

const SOURCE: &str = "src/fix-outcome-verification/render.ts";

/// ```typescript
/// renderFixEvaluation(result: FixEvaluation): string
/// ```
pub fn render_fix_evaluation(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFixEvaluation")
}

/// ```typescript
/// fixVerified(result: FixEvaluation): boolean
/// ```
pub fn fix_verified(_result_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "fixVerified")
}

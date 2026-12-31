//! Scaffold for `src/github-action/outputs.ts`.

const SOURCE: &str = "src/github-action/outputs.ts";

/// ```typescript
/// highestSeverity(findings: readonly Finding[]): string
/// ```
pub fn highest_severity(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "highestSeverity")
}

/// ```typescript
/// nextEndOfLife(findings: readonly Finding[]): string
/// ```
pub fn next_end_of_life(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "nextEndOfLife")
}

/// ```typescript
/// renderFindingsJson(findings: readonly Finding[]): string
/// ```
pub fn render_findings_json(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFindingsJson")
}

/// ```typescript
/// callback_31_18(finding)
/// ```
pub fn render_findings_json_callback_31_18(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_18")
}

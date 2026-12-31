//! Scaffold for `src/fix-outcome-verification/outcomes.ts`.

const SOURCE: &str = "src/fix-outcome-verification/outcomes.ts";

/// ```typescript
/// findingCounts(findings: readonly Finding[]): Map<string, number>
/// ```
pub fn finding_counts(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findingCounts")
}

/// ```typescript
/// compareTargetOutcomes(targets: readonly FixTarget[], before: readonly Finding[], after: readonly Finding[]): TargetOutcomes
/// ```
pub fn compare_target_outcomes(
    _targets_1: &[serde_json::Value],
    _before_2: &[crate::types::Finding],
    _after_3: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareTargetOutcomes")
}

/// ```typescript
/// callback_28_42({ key })
/// ```
pub fn compare_target_outcomes_callback_28_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_42")
}

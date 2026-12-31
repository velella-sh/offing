//! Scaffold for `src/fix-outcome-verification/targets.ts`.

const SOURCE: &str = "src/fix-outcome-verification/targets.ts";

/// ```typescript
/// outcomeKey(finding: Finding): string
/// ```
pub fn outcome_key(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "outcomeKey")
}

/// ```typescript
/// deletedLines(diff: string): Map<number, string>
/// ```
pub fn deleted_lines(_diff_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "deletedLines")
}

/// ```typescript
/// plannedLines(plan: FixPlan, available: readonly Fixer[])
/// ```
pub fn planned_lines(
    _plan_1: &serde_json::Value,
    _available_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plannedLines")
}

/// ```typescript
/// callback_39_44(fixer)
/// ```
pub fn planned_lines_callback_39_44(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_44")
}

/// ```typescript
/// callback_39_87(fixer)
/// ```
pub fn planned_lines_callback_39_87(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_87")
}

/// ```typescript
/// covers(finding: Finding)
/// ```
pub fn planned_lines_covers(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "covers")
}

/// ```typescript
/// recordFixTargets(findings: readonly Finding[], plan: FixPlan, available: readonly Fixer[] = fixers): readonly FixTarget[]
/// ```
pub fn record_fix_targets(
    _findings_1: &[crate::types::Finding],
    _plan_2: &serde_json::Value,
    _available_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "recordFixTargets")
}

/// ```typescript
/// callback_60_46({ findingId })
/// ```
pub fn record_fix_targets_callback_60_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_46")
}

/// ```typescript
/// callback_66_36(finding): FixTarget[]
/// ```
pub fn record_fix_targets_callback_66_36(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_66_36")
}

/// ```typescript
/// callback_72_14({ covers })
/// ```
pub fn record_fix_targets_callback_66_36_callback_72_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_14")
}

/// ```typescript
/// callback_88_18(a, b)
/// ```
pub fn record_fix_targets_callback_88_18(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_18")
}

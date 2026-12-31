//! Scaffold for `src/plan-build.ts`.

const SOURCE: &str = "src/plan-build.ts";

/// ```typescript
/// sanitizeGitRefSegment(value: string): string
/// ```
pub fn sanitize_git_ref_segment(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sanitizeGitRefSegment")
}

/// ```typescript
/// branchForFinding(ruleId: string, findingId: string): string
/// ```
pub fn branch_for_finding(_rule_id_1: &str, _finding_id_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "branchForFinding")
}

/// ```typescript
/// emptyBySeverity(): Record<Severity, number>
/// ```
pub fn empty_by_severity() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyBySeverity")
}

/// ```typescript
/// callback_33_48(severity)
/// ```
pub fn empty_by_severity_callback_33_48(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_48")
}

/// ```typescript
/// buildPlan(scan: ScanResult, options?: BuildPlanOptions): Plan
/// ```
pub fn build_plan(
    _scan_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::Plan> {
    crate::stub(SOURCE, "buildPlan")
}

/// ```typescript
/// callback_45_66(finding)
/// ```
pub fn build_plan_callback_45_66(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_66")
}

/// ```typescript
/// callback_56_14(left, right)
/// ```
pub fn build_plan_callback_56_14(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_14")
}

/// ```typescript
/// callback_60_37(itemIds, index)
/// ```
pub fn build_plan_callback_60_37(
    _item_ids_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_37")
}

/// ```typescript
/// callback_65_39(item)
/// ```
pub fn build_plan_callback_65_39(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_39")
}

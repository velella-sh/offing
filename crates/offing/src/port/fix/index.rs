//! Scaffold for `src/fix/index.ts`.

const SOURCE: &str = "src/fix/index.ts";

/// ```typescript
/// planFixReport(result: ScanResult, available: Fixer[] = fixers): Promise<FixPlan>
/// ```
pub fn plan_fix_report(
    _result_1: &crate::types::ScanResult,
    _available_2: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planFixReport")
}

/// ```typescript
/// refuse(finding, reason)
/// ```
pub fn plan_fix_report_refuse(
    _finding_1: &serde_json::Value,
    _reason_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "refuse")
}

/// ```typescript
/// callback_31_16(a, b)
/// ```
pub fn plan_fix_report_callback_31_16(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_16")
}

/// ```typescript
/// callback_33_5(a, b)
/// ```
pub fn plan_fix_report_callback_33_5(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_5")
}

/// ```typescript
/// planFixes(result: ScanResult, available: Fixer[] = fixers): Promise<FilePatch[]>
/// ```
pub fn plan_fixes(
    _result_1: &crate::types::ScanResult,
    _available_2: Option<&[serde_json::Value]>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFixes")
}

/// ```typescript
/// callback_47_63({ path, diff })
/// ```
pub fn plan_fixes_callback_47_63(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_63")
}

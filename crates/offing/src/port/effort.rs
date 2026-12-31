//! Scaffold for `src/effort.ts`.

const SOURCE: &str = "src/effort.ts";

/// ```typescript
/// reason(factor: EffortReason["factor"], detail: string): EffortReason
/// ```
pub fn reason(
    _factor_1: &serde_json::Value,
    _detail_2: &str,
) -> crate::StubResult<crate::types::EffortReason> {
    crate::stub(SOURCE, "reason")
}

/// ```typescript
/// count(total: number, noun: string): string
/// ```
pub fn count(_total_1: f64, _noun_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "count")
}

/// ```typescript
/// hours(value: number): number
/// ```
pub fn hours(_value_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "hours")
}

/// ```typescript
/// receiptEvidence(ruleId: string, receipts: readonly PublicReceipt[])
/// ```
pub fn receipt_evidence(
    _rule_id_1: &str,
    _receipts_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "receiptEvidence")
}

/// ```typescript
/// estimateEffort(finding: Finding, repositoryFiles: readonly string[], receipts: readonly PublicReceipt[] = PUBLIC_RECEIPTS): Effort
/// ```
pub fn estimate_effort(
    _finding_1: &crate::types::Finding,
    _repository_files_2: &[String],
    _receipts_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<crate::types::Effort> {
    crate::stub(SOURCE, "estimateEffort")
}

/// ```typescript
/// callback_35_51(usage)
/// ```
pub fn estimate_effort_callback_35_51(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_51")
}

/// ```typescript
/// callback_36_31(fixer)
/// ```
pub fn estimate_effort_callback_36_31(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_31")
}

/// ```typescript
/// withEffort(result: ScanResult): ScanResult
/// ```
pub fn with_effort(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "withEffort")
}

/// ```typescript
/// callback_57_53(f)
/// ```
pub fn with_effort_callback_57_53(
    _f_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_53")
}

/// ```typescript
/// effortRange({ lowHours, likelyHours, highHours }: Effort): string
/// ```
pub fn effort_range(_binding_1: &crate::types::Effort) -> crate::StubResult<String> {
    crate::stub(SOURCE, "effortRange")
}

/// ```typescript
/// effortLines(effort: Effort): string[]
/// ```
pub fn effort_lines(_effort_1: &crate::types::Effort) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "effortLines")
}

/// ```typescript
/// callback_67_64(entry)
/// ```
pub fn effort_lines_callback_67_64(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_64")
}

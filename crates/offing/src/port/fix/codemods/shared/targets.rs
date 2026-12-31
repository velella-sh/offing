//! Scaffold for `src/fix/codemods/shared/targets.ts`.

const SOURCE: &str = "src/fix/codemods/shared/targets.ts";

/// ```typescript
/// syntheticFinding(rule: { id: string; title: string; severity: Severity }, usage: SourceUsage, columnInId = false): Finding
/// ```
pub fn synthetic_finding(
    _rule_1: &serde_json::Value,
    _usage_2: &crate::types::SourceUsage,
    _column_in_id_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "syntheticFinding")
}

/// ```typescript
/// refusalAt(refuse: Refuse | undefined, rule: { id: string; title: string; severity: Severity }, language: SourceLanguage, location: SourceLocation, reason: string): void
/// ```
pub fn refusal_at(
    _refuse_1: Option<&serde_json::Value>,
    _rule_2: &serde_json::Value,
    _language_3: &crate::types::SourceLanguage,
    _location_4: &crate::types::SourceLocation,
    _reason_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refusalAt")
}

/// ```typescript
/// analyzeTargets<Rule extends { id: string }>(result: ScanResult, rules: readonly Rule[], options: TargetOptions<Rule>): Promise<TargetAnalysis<Rule>>
/// ```
pub fn analyze_targets(
    _result_1: &crate::types::ScanResult,
    _rules_2: &[serde_json::Value],
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeTargets")
}

/// ```typescript
/// callback_82_45(rule: Rule)
/// ```
pub fn analyze_targets_callback_82_45(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_45")
}

/// ```typescript
/// callback_84_15(rule)
/// ```
pub fn analyze_targets_callback_84_15(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_15")
}

/// ```typescript
/// callback_84_58(finding)
/// ```
pub fn analyze_targets_callback_84_15_callback_84_58(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_58")
}

/// ```typescript
/// callback_86_32(rule)
/// ```
pub fn analyze_targets_callback_86_32(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_32")
}

/// ```typescript
/// callback_88_20(rule)
/// ```
pub fn analyze_targets_callback_88_20(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_20")
}

/// ```typescript
/// callback_92_43(analysis)
/// ```
pub fn analyze_targets_callback_92_43(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_43")
}

//! Scaffold for `src/reporters/sarif.ts`.

const SOURCE: &str = "src/reporters/sarif.ts";

/// ```typescript
/// sarifHelp(finding: Finding): { text: string; markdown: string }
/// ```
pub fn sarif_help(_finding_1: &crate::types::Finding) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sarifHelp")
}

/// ```typescript
/// add(plain: string, rich = plain)
/// ```
pub fn sarif_help_add(
    _plain_1: &str,
    _rich_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// callback_34_39(step, index)
/// ```
pub fn sarif_help_callback_34_39(
    _step_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_39")
}

/// ```typescript
/// callback_39_49(item)
/// ```
pub fn sarif_help_callback_39_49(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_49")
}

/// ```typescript
/// callback_40_56(item)
/// ```
pub fn sarif_help_callback_40_56(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_56")
}

/// ```typescript
/// callback_45_43(source)
/// ```
pub fn sarif_help_callback_45_43(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_43")
}

/// ```typescript
/// callback_46_50(source)
/// ```
pub fn sarif_help_callback_46_50(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_50")
}

/// ```typescript
/// lifecycleProperties(finding: Finding)
/// ```
pub fn lifecycle_properties(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lifecycleProperties")
}

/// ```typescript
/// sarifRules(findings: readonly Finding[], ruleIds: readonly string[])
/// ```
pub fn sarif_rules(
    _findings_1: &[crate::types::Finding],
    _rule_ids_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sarifRules")
}

/// ```typescript
/// callback_63_26(ruleId)
/// ```
pub fn sarif_rules_callback_63_26(
    _rule_id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_26")
}

/// ```typescript
/// callback_64_35(candidate)
/// ```
pub fn sarif_rules_callback_63_26_callback_64_35(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_35")
}

/// ```typescript
/// sarifResult(finding: Finding, ruleIds: readonly string[], justification: string | undefined)
/// ```
pub fn sarif_result(
    _finding_1: &crate::types::Finding,
    _rule_ids_2: &[String],
    _justification_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sarifResult")
}

/// ```typescript
/// reportProperties(result: ScanResult, options?: ReporterOptions)
/// ```
pub fn report_properties(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportProperties")
}

/// ```typescript
/// renderSarif(result: ScanResult, options?: ReporterOptions): string
/// ```
pub fn render_sarif(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSarif")
}

/// ```typescript
/// callback_137_19({ id })
/// ```
pub fn render_sarif_callback_137_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_19")
}

/// ```typescript
/// callback_138_21({ id })
/// ```
pub fn render_sarif_callback_138_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_21")
}

/// ```typescript
/// callback_141_44(finding)
/// ```
pub fn render_sarif_callback_141_44(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_44")
}

/// ```typescript
/// callback_159_31(finding)
/// ```
pub fn render_sarif_callback_159_31(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_31")
}

//! Scaffold for `src/engine/resolve.ts`.

const SOURCE: &str = "src/engine/resolve.ts";

/// ```typescript
/// scanSelectorMatches(value: string, detector: string, ruleId: string): boolean
/// ```
pub fn scan_selector_matches(
    _value_1: &str,
    _detector_2: &str,
    _rule_id_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "scanSelectorMatches")
}

/// ```typescript
/// applyScanSelection(result: ScanResult, selection: ScanSelection): ScanResult
/// ```
pub fn apply_scan_selection(
    _result_1: &crate::types::ScanResult,
    _selection_2: &crate::types::ScanSelection,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "applyScanSelection")
}

/// ```typescript
/// included(ruleId: string, detector: string): boolean
/// ```
pub fn apply_scan_selection_included(
    _rule_id_1: &str,
    _detector_2: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "included")
}

/// ```typescript
/// callback_20_37(value)
/// ```
pub fn apply_scan_selection_included_callback_20_37(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_37")
}

/// ```typescript
/// callback_21_44(value)
/// ```
pub fn apply_scan_selection_included_callback_21_44(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_44")
}

/// ```typescript
/// callback_22_43(finding)
/// ```
pub fn apply_scan_selection_callback_22_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_43")
}

/// ```typescript
/// callback_23_69(reference)
/// ```
pub fn apply_scan_selection_callback_23_69(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_69")
}

/// ```typescript
/// referenceKey(reference: UnclassifiedReference): string
/// ```
pub fn reference_key(
    _reference_1: &crate::types::UnclassifiedReference,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "referenceKey")
}

/// ```typescript
/// sortReferences(references: readonly UnclassifiedReference[]): UnclassifiedReference[]
/// ```
pub fn sort_references(
    _references_1: &[crate::types::UnclassifiedReference],
) -> crate::StubResult<Vec<crate::types::UnclassifiedReference>> {
    crate::stub(SOURCE, "sortReferences")
}

/// ```typescript
/// callback_47_31(left, right)
/// ```
pub fn sort_references_callback_47_31(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_31")
}

/// ```typescript
/// withAdvisories(findings: readonly Finding[], advisories: ReadonlyMap<string, readonly string[]>): Finding[]
/// ```
pub fn with_advisories(
    _findings_1: &[crate::types::Finding],
    _advisories_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "withAdvisories")
}

/// ```typescript
/// callback_55_23(finding)
/// ```
pub fn with_advisories_callback_55_23(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_23")
}

/// ```typescript
/// sortFindings(findings: readonly Finding[]): Finding[]
/// ```
pub fn sort_findings(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "sortFindings")
}

/// ```typescript
/// callback_63_43(left, right)
/// ```
pub fn sort_findings_callback_63_43(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_43")
}

//! Scaffold for `src/rule-finding.ts`.

const SOURCE: &str = "src/rule-finding.ts";

/// ```typescript
/// ruleFinding(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding
/// ```
pub fn rule_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "ruleFinding")
}

/// ```typescript
/// compareByLocation(left: Located, right: Located): number
/// ```
pub fn compare_by_location(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareByLocation")
}

/// ```typescript
/// sortFindings(findings: DetectorFinding[]): void
/// ```
pub fn sort_findings(_findings_1: &[crate::types::DetectorFinding]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "sortFindings")
}

/// ```typescript
/// callback_32_17(left, right)
/// ```
pub fn sort_findings_callback_32_17(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_17")
}

//! Scaffold for `src/reporters/shared.ts`.

const SOURCE: &str = "src/reporters/shared.ts";

/// ```typescript
/// displayLocation(location: SourceLocation): string
/// ```
pub fn display_location(_location_1: &crate::types::SourceLocation) -> crate::StubResult<String> {
    crate::stub(SOURCE, "displayLocation")
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// findingOrder(left: Finding, right: Finding): number
/// ```
pub fn finding_order(
    _left_1: &crate::types::Finding,
    _right_2: &crate::types::Finding,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "findingOrder")
}

/// ```typescript
/// describeData(data: DataInfo): string
/// ```
pub fn describe_data(_data_1: &crate::types::DataInfo) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describeData")
}

/// ```typescript
/// severityRank(severity: Severity)
/// ```
pub fn severity_rank(_severity_1: &crate::types::Severity) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "severityRank")
}

/// ```typescript
/// escapeMarkdown(value: string | number): string
/// ```
pub fn escape_markdown(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeMarkdown")
}

/// ```typescript
/// callback_105_10(line)
/// ```
pub fn escape_markdown_callback_105_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_10")
}

/// ```typescript
/// callback_105_66(character)
/// ```
pub fn escape_markdown_callback_105_10_callback_105_66(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_66")
}

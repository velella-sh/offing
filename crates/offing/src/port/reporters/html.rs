//! Scaffold for `src/reporters/html.ts`.

const SOURCE: &str = "src/reporters/html.ts";

/// ```typescript
/// escapeHtml(value: string | number): string
/// ```
pub fn escape_html(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeHtml")
}

/// ```typescript
/// callback_16_44(char)
/// ```
pub fn escape_html_callback_16_44(
    _char_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_44")
}

/// ```typescript
/// severityLabel(severity: Severity): string
/// ```
pub fn severity_label(_severity_1: &crate::types::Severity) -> crate::StubResult<String> {
    crate::stub(SOURCE, "severityLabel")
}

/// ```typescript
/// htmlSource(source: { title: string; url: string }): string
/// ```
pub fn html_source(_source_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlSource")
}

/// ```typescript
/// htmlFinding(finding: Finding): string
/// ```
pub fn html_finding(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlFinding")
}

/// ```typescript
/// callback_99_21([name, value])
/// ```
pub fn html_finding_callback_99_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_21")
}

/// ```typescript
/// htmlSummary(findings: readonly Finding[]): string
/// ```
pub fn html_summary(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlSummary")
}

/// ```typescript
/// count(severity: Severity)
/// ```
pub fn html_summary_count(
    _severity_1: &crate::types::Severity,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "count")
}

/// ```typescript
/// callback_107_57(finding)
/// ```
pub fn html_summary_count_callback_107_57(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_57")
}

/// ```typescript
/// callback_112_34(severity)
/// ```
pub fn html_summary_callback_112_34(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_34")
}

/// ```typescript
/// callback_113_34(severity)
/// ```
pub fn html_summary_callback_113_34(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_34")
}

/// ```typescript
/// htmlForecast(forecast: Forecast): string
/// ```
pub fn html_forecast(_forecast_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlForecast")
}

/// ```typescript
/// callback_121_42(group)
/// ```
pub fn html_forecast_callback_121_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_42")
}

/// ```typescript
/// callback_123_28(event)
/// ```
pub fn html_forecast_callback_123_28(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_28")
}

/// ```typescript
/// htmlTreemap(findings: readonly Finding[]): string
/// ```
pub fn html_treemap(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlTreemap")
}

/// ```typescript
/// htmlGroups(findings: readonly Finding[]): string
/// ```
pub fn html_groups(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "htmlGroups")
}

/// ```typescript
/// callback_166_39(finding)
/// ```
pub fn html_groups_callback_166_39(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_39")
}

/// ```typescript
/// callback_172_47(finding)
/// ```
pub fn html_groups_callback_172_47(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_47")
}

/// ```typescript
/// callback_176_39(finding)
/// ```
pub fn html_groups_callback_176_39(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_39")
}

/// ```typescript
/// renderHtml(result: ScanResult, options: HtmlOptions = {}): string
/// ```
pub fn render_html(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderHtml")
}

/// ```typescript
/// callback_205_40(diagnostic)
/// ```
pub fn render_html_callback_205_40(
    _diagnostic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_40")
}

/// ```typescript
/// render(result, options = {})
/// ```
pub fn render(
    _result_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "render")
}

//! Scaffold for `src/session-report/render.ts`.

const SOURCE: &str = "src/session-report/render.ts";

/// ```typescript
/// escapeMarkdown(value: string): string
/// ```
pub fn escape_markdown(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeMarkdown")
}

/// ```typescript
/// escapeXml(value: string): string
/// ```
pub fn escape_xml(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeXml")
}

/// ```typescript
/// callback_9_72(character)
/// ```
pub fn escape_xml_callback_9_72(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_9_72")
}

/// ```typescript
/// rows({ counts, checks, coverage }: SessionReport): [string, number][]
/// ```
pub fn rows(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rows")
}

/// ```typescript
/// ruleLine(rule: SessionReport["rules"][number]): string
/// ```
pub fn rule_line(_rule_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ruleLine")
}

/// ```typescript
/// markdown(report: SessionReport): string
/// ```
pub fn markdown(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "markdown")
}

/// ```typescript
/// callback_47_25([label, count])
/// ```
pub fn markdown_callback_47_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_25")
}

/// ```typescript
/// callback_50_46(rule)
/// ```
pub fn markdown_callback_50_46(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_46")
}

/// ```typescript
/// svg(report: SessionReport): string
/// ```
pub fn svg(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "svg")
}

/// ```typescript
/// callback_60_25([label, count])
/// ```
pub fn svg_callback_60_25(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_25")
}

/// ```typescript
/// callback_69_7(line, index)
/// ```
pub fn svg_callback_69_7(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_7")
}

/// ```typescript
/// renderSessionReport(report: SessionReport, format: SessionFormat): string
/// ```
pub fn render_session_report(
    _report_1: &serde_json::Value,
    _format_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSessionReport")
}

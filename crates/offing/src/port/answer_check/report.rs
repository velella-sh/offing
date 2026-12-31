//! Scaffold for `src/answer-check/report.ts`.

const SOURCE: &str = "src/answer-check/report.ts";

/// ```typescript
/// inline(value: string): string
/// ```
pub fn inline(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "inline")
}

/// ```typescript
/// renderCheck(check: AnswerCheck): string[]
/// ```
pub fn render_check(_check_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderCheck")
}

/// ```typescript
/// callback_28_27({ line, ruleId, title, severity, sources, replacement, suggestedVersion, fixCommand })
/// ```
pub fn render_check_callback_28_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_27")
}

/// ```typescript
/// callback_29_42({ url })
/// ```
pub fn render_check_callback_28_27_callback_29_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_42")
}

/// ```typescript
/// renderAnswerMarkdown(report: AnswerReport): string
/// ```
pub fn render_answer_markdown(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderAnswerMarkdown")
}

/// ```typescript
/// callback_48_30({ number, line, virtualPath, checks })
/// ```
pub fn render_answer_markdown_callback_48_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_30")
}

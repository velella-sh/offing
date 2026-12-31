//! Scaffold for `src/reporters/chat.ts`.

const SOURCE: &str = "src/reporters/chat.ts";

/// ```typescript
/// sortedFindings(result: ScanResult): Finding[]
/// ```
pub fn sorted_findings(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "sortedFindings")
}

/// ```typescript
/// callback_20_5(left, right)
/// ```
pub fn sorted_findings_callback_20_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_5")
}

/// ```typescript
/// chatHeadline(findings: Finding[]): string
/// ```
pub fn chat_headline(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "chatHeadline")
}

/// ```typescript
/// callback_30_10(severity)
/// ```
pub fn chat_headline_callback_30_10(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_10")
}

/// ```typescript
/// callback_30_51(finding)
/// ```
pub fn chat_headline_callback_30_10_callback_30_51(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_51")
}

/// ```typescript
/// callback_31_13([, count])
/// ```
pub fn chat_headline_callback_31_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_13")
}

/// ```typescript
/// callback_32_10([severity, count])
/// ```
pub fn chat_headline_callback_32_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_10")
}

/// ```typescript
/// escapeSlack(value: string): string
/// ```
pub fn escape_slack(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeSlack")
}

/// ```typescript
/// clipSlack(text: string, max: number): string
/// ```
pub fn clip_slack(_text_1: &str, _max_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "clipSlack")
}

/// ```typescript
/// renderSlack(result: ScanResult): string
/// ```
pub fn render_slack(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSlack")
}

/// ```typescript
/// callback_65_49(finding)
/// ```
pub fn render_slack_callback_65_49(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_49")
}

/// ```typescript
/// renderTeams(result: ScanResult): string
/// ```
pub fn render_teams(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderTeams")
}

/// ```typescript
/// callback_102_53(finding)
/// ```
pub fn render_teams_callback_102_53(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_53")
}

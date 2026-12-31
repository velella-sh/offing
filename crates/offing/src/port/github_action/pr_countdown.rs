//! Scaffold for `src/github-action/pr-countdown.ts`.

const SOURCE: &str = "src/github-action/pr-countdown.ts";

/// ```typescript
/// countdownFor(finding: Finding, now: number)
/// ```
pub fn countdown_for(
    _finding_1: &crate::types::Finding,
    _now_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "countdownFor")
}

/// ```typescript
/// short(text: string): string
/// ```
pub fn short(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "short")
}

/// ```typescript
/// link(label: string, destination: string): string
/// ```
pub fn link(_label_1: &str, _destination_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "link")
}

/// ```typescript
/// renderRow(finding: Finding, receiptUrl: string | undefined): string
/// ```
pub fn render_row(
    _finding_1: &crate::types::Finding,
    _receipt_url_2: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRow")
}

/// ```typescript
/// daysLabel(days: number): string
/// ```
pub fn days_label(_days_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "daysLabel")
}

/// ```typescript
/// renderPrCountdown(context: PullRequestCountdown): string[]
/// ```
pub fn render_pr_countdown(_context_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderPrCountdown")
}

/// ```typescript
/// callback_56_14(finding)
/// ```
pub fn render_pr_countdown_callback_56_14(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_14")
}

/// ```typescript
/// callback_60_11(a, b)
/// ```
pub fn render_pr_countdown_callback_60_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_11")
}

/// ```typescript
/// callback_71_28({ days })
/// ```
pub fn render_pr_countdown_callback_71_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_28")
}

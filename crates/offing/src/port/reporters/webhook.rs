//! Scaffold for `src/reporters/webhook.ts`.

const SOURCE: &str = "src/reporters/webhook.ts";

/// ```typescript
/// renderWebhook(result: ScanResult): string
/// ```
pub fn render_webhook(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderWebhook")
}

/// ```typescript
/// callback_23_28(severity)
/// ```
pub fn render_webhook_callback_23_28(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_28")
}

/// ```typescript
/// callback_25_27(finding)
/// ```
pub fn render_webhook_callback_23_28_callback_25_27(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_27")
}

/// ```typescript
/// callback_29_28(finding)
/// ```
pub fn render_webhook_callback_29_28(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_28")
}

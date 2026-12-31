//! Scaffold for `src/mermaid.ts`.

const SOURCE: &str = "src/mermaid.ts";

/// ```typescript
/// escapeMermaid(value: string): string
/// ```
pub fn escape_mermaid(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeMermaid")
}

/// ```typescript
/// callback_19_24(character)
/// ```
pub fn escape_mermaid_callback_19_24(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_24")
}

/// ```typescript
/// escapeMermaidLabel(value: string): string
/// ```
pub fn escape_mermaid_label(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeMermaidLabel")
}

/// ```typescript
/// callback_24_50(character)
/// ```
pub fn escape_mermaid_label_callback_24_50(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_50")
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// chart(windows: readonly SupportWindow[], asOf: string): string
/// ```
pub fn chart(_windows_1: &[serde_json::Value], _as_of_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "chart")
}

/// ```typescript
/// callback_43_5(left, right)
/// ```
pub fn chart_callback_43_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_5")
}

/// ```typescript
/// callback_59_49(window)
/// ```
pub fn chart_callback_59_49(_window_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_49")
}

/// ```typescript
/// callback_61_39(candidate)
/// ```
pub fn chart_callback_61_39(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_39")
}

/// ```typescript
/// renderScanMermaid(result: ScanResult, asOf: string): string
/// ```
pub fn render_scan_mermaid(
    _result_1: &crate::types::ScanResult,
    _as_of_2: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderScanMermaid")
}

/// ```typescript
/// renderForecastMermaid(forecast: Forecast): string
/// ```
pub fn render_forecast_mermaid(_forecast_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastMermaid")
}

/// ```typescript
/// callback_97_14(group)
/// ```
pub fn render_forecast_mermaid_callback_97_14(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_14")
}

/// ```typescript
/// callback_98_10(event)
/// ```
pub fn render_forecast_mermaid_callback_98_10(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_10")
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

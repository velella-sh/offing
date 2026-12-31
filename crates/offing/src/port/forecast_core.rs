//! Scaffold for `src/forecast-core.ts`.

const SOURCE: &str = "src/forecast-core.ts";

/// ```typescript
/// buildForecastReport(scan: LifecycleScan, rules: readonly RegistryV2Rule[], today: string, months: number, noData: UnclassifiedReference[], predictions: readonly ForecastPrediction[] = []): RepositoryForecast
/// ```
pub fn build_forecast_report(
    _scan_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _today_3: &str,
    _months_4: f64,
    _no_data_5: &[crate::types::UnclassifiedReference],
    _predictions_6: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildForecastReport")
}

/// ```typescript
/// callback_28_38(finding)
/// ```
pub fn build_forecast_report_callback_28_38(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_38")
}

/// ```typescript
/// callback_34_39({ date })
/// ```
pub fn build_forecast_report_callback_34_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_39")
}

/// ```typescript
/// forecastWeather(events: readonly ForecastEvent[], hasNoData: boolean): "clear" | "cloudy" | "storm"
/// ```
pub fn forecast_weather(
    _events_1: &[serde_json::Value],
    _has_no_data_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "forecastWeather")
}

/// ```typescript
/// callback_48_19({ severity })
/// ```
pub fn forecast_weather_callback_48_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_19")
}

/// ```typescript
/// singleLine(text: string): string
/// ```
pub fn single_line(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "singleLine")
}

/// ```typescript
/// callback_56_5(character)
/// ```
pub fn single_line_callback_56_5(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_5")
}

/// ```typescript
/// locationText({ path, line }: SourceLocation): string
/// ```
pub fn location_text(_binding_1: &crate::types::SourceLocation) -> crate::StubResult<String> {
    crate::stub(SOURCE, "locationText")
}

/// ```typescript
/// ebbProduct({ component, reference }: UnclassifiedReference): { name: string; purl?: string }
/// ```
pub fn ebb_product(
    _binding_1: &crate::types::UnclassifiedReference,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ebbProduct")
}

/// ```typescript
/// ebbRequestUrl(entry: UnclassifiedReference): string
/// ```
pub fn ebb_request_url(
    _entry_1: &crate::types::UnclassifiedReference,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ebbRequestUrl")
}

/// ```typescript
/// renderForecastText(forecast: RepositoryForecast): string
/// ```
pub fn render_forecast_text(_forecast_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastText")
}

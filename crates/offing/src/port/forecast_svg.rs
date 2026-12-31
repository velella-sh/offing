//! Scaffold for `src/forecast-svg.ts`.

const SOURCE: &str = "src/forecast-svg.ts";

/// ```typescript
/// escape(value: string): string
/// ```
pub fn escape(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escape")
}

/// ```typescript
/// callback_29_29(character)
/// ```
pub fn escape_callback_29_29(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_29")
}

/// ```typescript
/// pad(value: number): string
/// ```
pub fn pad(_value_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pad")
}

/// ```typescript
/// monthKeys(start: string, end: string): string[]
/// ```
pub fn month_keys(_start_1: &str, _end_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "monthKeys")
}

/// ```typescript
/// dayNumber(date: string): number
/// ```
pub fn day_number(_date_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "dayNumber")
}

/// ```typescript
/// laneY(severity: Severity): number
/// ```
pub fn lane_y(_severity_1: &crate::types::Severity) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "laneY")
}

/// ```typescript
/// describe(event: ForecastEvent): string
/// ```
pub fn describe(_event_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describe")
}

/// ```typescript
/// monthTicks(forecast: Forecast, inner: number, xFor: (date: string) => number): string[]
/// ```
pub fn month_ticks(
    _forecast_1: &serde_json::Value,
    _inner_2: f64,
    _x_for_3: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "monthTicks")
}

/// ```typescript
/// callback_92_19(month, index)
/// ```
pub fn month_ticks_callback_92_19(
    _month_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_19")
}

/// ```typescript
/// eventMarkers(events: readonly ForecastEventItem[], xFor: (date: string) => number): string[]
/// ```
pub fn event_markers(
    _events_1: &[serde_json::Value],
    _x_for_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "eventMarkers")
}

/// ```typescript
/// callback_105_21(event)
/// ```
pub fn event_markers_callback_105_21(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_21")
}

/// ```typescript
/// predictionLane(predictions: readonly ForecastPrediction[], xFor: (date: string) => number): string[]
/// ```
pub fn prediction_lane(
    _predictions_1: &[serde_json::Value],
    _x_for_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "predictionLane")
}

/// ```typescript
/// callback_115_24(prediction)
/// ```
pub fn prediction_lane_callback_115_24(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_24")
}

/// ```typescript
/// eventBars(events: readonly ForecastEventItem[], xFor: (date: string) => number): string[]
/// ```
pub fn event_bars(
    _events_1: &[serde_json::Value],
    _x_for_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "eventBars")
}

/// ```typescript
/// callback_127_21(event, index)
/// ```
pub fn event_bars_callback_127_21(
    _event_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_21")
}

/// ```typescript
/// renderForecastSvg(forecast: Forecast & { predictions?: readonly ForecastPrediction[] }, options: ForecastSvgOptions = {}): string
/// ```
pub fn render_forecast_svg(
    _forecast_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastSvg")
}

/// ```typescript
/// xFor(date: string): number
/// ```
pub fn render_forecast_svg_x_for(_date_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "xFor")
}

/// ```typescript
/// callback_157_42(group)
/// ```
pub fn render_forecast_svg_callback_157_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_42")
}

/// ```typescript
/// callback_180_7(severity, index)
/// ```
pub fn render_forecast_svg_callback_180_7(
    _severity_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_180_7")
}

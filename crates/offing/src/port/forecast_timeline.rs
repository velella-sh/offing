//! Scaffold for `src/forecast-timeline.ts`.

const SOURCE: &str = "src/forecast-timeline.ts";

/// ```typescript
/// forecastBuckets(forecast: Forecast, predictions: readonly ForecastPrediction[] = []): ForecastBucket[]
/// ```
pub fn forecast_buckets(
    _forecast_1: &serde_json::Value,
    _predictions_2: Option<&[serde_json::Value]>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "forecastBuckets")
}

/// ```typescript
/// callback_35_37(months)
/// ```
pub fn forecast_buckets_callback_35_37(
    _months_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_37")
}

/// ```typescript
/// callback_37_32(months)
/// ```
pub fn forecast_buckets_callback_37_32(
    _months_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_32")
}

/// ```typescript
/// callback_38_51()
/// ```
pub fn forecast_buckets_callback_38_51() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_51")
}

/// ```typescript
/// callback_40_42(group)
/// ```
pub fn forecast_buckets_callback_40_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_42")
}

/// ```typescript
/// callback_41_15(left, right)
/// ```
pub fn forecast_buckets_callback_41_15(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_15")
}

/// ```typescript
/// callback_43_28(until)
/// ```
pub fn forecast_buckets_callback_43_28(
    _until_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_28")
}

/// ```typescript
/// callback_45_58()
/// ```
pub fn forecast_buckets_callback_45_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_58")
}

/// ```typescript
/// callback_47_30(until)
/// ```
pub fn forecast_buckets_callback_47_30(
    _until_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_30")
}

/// ```typescript
/// callback_50_23(to, index)
/// ```
pub fn forecast_buckets_callback_50_23(
    _to_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_23")
}

/// ```typescript
/// callback_52_34(event)
/// ```
pub fn forecast_buckets_callback_50_23_callback_52_34(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_34")
}

/// ```typescript
/// plural(count: number, noun: string): string
/// ```
pub fn plural(_count_1: f64, _noun_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "plural")
}

/// ```typescript
/// windowMonths(from: string, to: string): string[]
/// ```
pub fn window_months(_from_1: &str, _to_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "windowMonths")
}

/// ```typescript
/// index(date: string): number
/// ```
pub fn window_months_index(_date_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "index")
}

/// ```typescript
/// timelineRows(forecast: TimelineForecast, months: readonly string[]): TimelineRow[]
/// ```
pub fn timeline_rows(
    _forecast_1: &serde_json::Value,
    _months_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "timelineRows")
}

/// ```typescript
/// callback_111_46(group)
/// ```
pub fn timeline_rows_callback_111_46(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_46")
}

/// ```typescript
/// callback_112_21(month)
/// ```
pub fn timeline_rows_callback_112_21(
    _month_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_21")
}

/// ```typescript
/// callback_117_31(count, event)
/// ```
pub fn timeline_rows_callback_112_21_callback_117_31(
    _count_1: &serde_json::Value,
    _event_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_117_31")
}

/// ```typescript
/// callback_118_56({ date })
/// ```
pub fn timeline_rows_callback_112_21_callback_118_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_56")
}

/// ```typescript
/// predictionText({ date, purl, interval, confidence }: ForecastPrediction): string
/// ```
pub fn prediction_text(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "predictionText")
}

/// ```typescript
/// detailOf(row: TimelineRow): string
/// ```
pub fn detail_of(_row_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detailOf")
}

/// ```typescript
/// renderForecastTimeline(forecast: TimelineForecast, options: ForecastTimelineOptions = {}): string
/// ```
pub fn render_forecast_timeline(
    _forecast_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastTimeline")
}

/// ```typescript
/// callback_148_44(row)
/// ```
pub fn render_forecast_timeline_callback_148_44(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_44")
}

/// ```typescript
/// callback_152_40(row)
/// ```
pub fn render_forecast_timeline_callback_152_40(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_40")
}

/// ```typescript
/// paint(text: string, sgr: string): string
/// ```
pub fn render_forecast_timeline_paint(_text_1: &str, _sgr_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "paint")
}

/// ```typescript
/// callback_170_39(prediction)
/// ```
pub fn render_forecast_timeline_callback_170_39(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_39")
}

//! Scaffold for `src/github-action/forecast.ts`.

const SOURCE: &str = "src/github-action/forecast.ts";

/// ```typescript
/// readForecastMonths(input = "6"): number
/// ```
pub fn read_forecast_months(_input_1: Option<&serde_json::Value>) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "readForecastMonths")
}

/// ```typescript
/// selectForecastEvents(head: Forecast, base?: Forecast): Forecast
/// ```
pub fn select_forecast_events(
    _head_1: &serde_json::Value,
    _base_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectForecastEvents")
}

/// ```typescript
/// callback_35_10({ month, events })
/// ```
pub fn select_forecast_events_callback_35_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_10")
}

/// ```typescript
/// callback_37_29(event)
/// ```
pub fn select_forecast_events_callback_35_10_callback_37_29(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_29")
}

/// ```typescript
/// callback_43_13({ events })
/// ```
pub fn select_forecast_events_callback_43_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_13")
}

/// ```typescript
/// callback_44_31(count, { events })
/// ```
pub fn select_forecast_events_callback_44_31(
    _count_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_31")
}

/// ```typescript
/// renderForecastSummary(forecast: Forecast, pullRequest: boolean): string
/// ```
pub fn render_forecast_summary(
    _forecast_1: &serde_json::Value,
    _pull_request_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastSummary")
}

/// ```typescript
/// scanForecast(root: string, today: string, months: number, sha?: string)
/// ```
pub fn scan_forecast(
    _root_1: &str,
    _today_2: &str,
    _months_3: f64,
    _sha_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanForecast")
}

/// ```typescript
/// compareForecasts(root: string, today: string, months: number, refs: ForecastRefs)
/// ```
pub fn compare_forecasts(
    _root_1: &str,
    _today_2: &str,
    _months_3: f64,
    _refs_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareForecasts")
}

/// ```typescript
/// writeCalendar(directory: string, forecast: Forecast, findings: readonly Finding[])
/// ```
pub fn write_calendar(
    _directory_1: &str,
    _forecast_2: &serde_json::Value,
    _findings_3: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeCalendar")
}

/// ```typescript
/// callback_101_94()
/// ```
pub fn write_calendar_callback_101_94() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_94")
}

/// ```typescript
/// prepareForecast(root: string, directory: string, today: string, months: number, refs?: ForecastRefs): Promise<{ summary: string; calendarPath: string | undefined } | undefined>
/// ```
pub fn prepare_forecast(
    _root_1: &str,
    _directory_2: &str,
    _today_3: &str,
    _months_4: f64,
    _refs_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "prepareForecast")
}

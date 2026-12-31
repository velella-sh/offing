//! Scaffold for `src/forecast-ics.ts`.

const SOURCE: &str = "src/forecast-ics.ts";

/// ```typescript
/// escapeText(text: string): string
/// ```
pub fn escape_text(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeText")
}

/// ```typescript
/// callback_8_47(character)
/// ```
pub fn escape_text_callback_8_47(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_8_47")
}

/// ```typescript
/// foldLine(line: string): string
/// ```
pub fn fold_line(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "foldLine")
}

/// ```typescript
/// calendarDate(date: string): string
/// ```
pub fn calendar_date(_date_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "calendarDate")
}

/// ```typescript
/// eventDescription(event: ForecastEvent, replacements: ReadonlyMap<string, string>): string
/// ```
pub fn event_description(
    _event_1: &serde_json::Value,
    _replacements_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "eventDescription")
}

/// ```typescript
/// callback_48_48({ path, line })
/// ```
pub fn event_description_callback_48_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_48")
}

/// ```typescript
/// eventLines(event: CalendarDeadline, today: string): string[]
/// ```
pub fn event_lines(_event_1: &serde_json::Value, _today_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "eventLines")
}

/// ```typescript
/// predictedDeadline(prediction: ForecastPrediction): CalendarDeadline
/// ```
pub fn predicted_deadline(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "predictedDeadline")
}

/// ```typescript
/// renderForecastIcs(forecast: Forecast & { predictions?: readonly ForecastPrediction[] }, findings: readonly Pick<Finding, "id" | "replacement">[] = []): string
/// ```
pub fn render_forecast_ics(
    _forecast_1: &serde_json::Value,
    _findings_2: Option<&[serde_json::Value]>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderForecastIcs")
}

/// ```typescript
/// callback_120_14(group)
/// ```
pub fn render_forecast_ics_callback_120_14(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_14")
}

/// ```typescript
/// callback_121_13(event)
/// ```
pub fn render_forecast_ics_callback_121_13(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_13")
}

/// ```typescript
/// callback_122_10(event)
/// ```
pub fn render_forecast_ics_callback_122_10(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_10")
}

/// ```typescript
/// renderDeadlineCalendar(today: string, deadlines: readonly CalendarDeadline[]): string
/// ```
pub fn render_deadline_calendar(
    _today_1: &str,
    _deadlines_2: &[serde_json::Value],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDeadlineCalendar")
}

/// ```typescript
/// callback_132_36(event)
/// ```
pub fn render_deadline_calendar_callback_132_36(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_36")
}

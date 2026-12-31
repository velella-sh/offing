//! Scaffold for `src/fleet-forecast/input.ts`.

const SOURCE: &str = "src/fleet-forecast/input.ts";

/// ```typescript
/// callback_16_11(value)
/// ```
pub fn callback_16_11(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_11")
}

/// ```typescript
/// callback_19_39(owners)
/// ```
pub fn callback_19_39(_owners_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_39")
}

/// ```typescript
/// callback_24_23(path)
/// ```
pub fn callback_24_23(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_23")
}

/// ```typescript
/// callback_30_5({ path, line, column, jsonPointer }): SourceLocation
/// ```
pub fn callback_30_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<crate::types::SourceLocation> {
    crate::stub(SOURCE, "callback_30_5")
}

/// ```typescript
/// parseForecastRecording(source: unknown): ForecastRecording
/// ```
pub fn parse_forecast_recording(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseForecastRecording")
}

/// ```typescript
/// callback_87_45({ host, name: repository, status, commit, forecastEvidence })
/// ```
pub fn parse_forecast_recording_callback_87_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_45")
}

/// ```typescript
/// readForecastJson(file: string): Promise<unknown>
/// ```
pub fn read_forecast_json(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readForecastJson")
}

/// ```typescript
/// readPreviousForecast(file: string): Promise<FleetForecast>
/// ```
pub fn read_previous_forecast(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readPreviousForecast")
}

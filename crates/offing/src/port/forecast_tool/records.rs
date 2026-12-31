//! Scaffold for `src/forecast-tool/records.ts`.

const SOURCE: &str = "src/forecast-tool/records.ts";

/// ```typescript
/// sourceRecords(root: string, repository?: RepositorySources): DetailRecord[]
/// ```
pub fn source_records(
    _root_1: &str,
    _repository_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sourceRecords")
}

/// ```typescript
/// file(path: string): DetailRecord
/// ```
pub fn source_records_file(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// callback_28_31(skip): DetailRecord
/// ```
pub fn source_records_callback_28_31(
    _skip_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_31")
}

/// ```typescript
/// calendarRecord({ forecast, replacements }: ForecastReport)
/// ```
pub fn calendar_record(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "calendarRecord")
}

/// ```typescript
/// toForecastRecords(report: ForecastReport, dataVersion: string, repository?: RepositorySources): ForecastRecords
/// ```
pub fn to_forecast_records(
    _report_1: &serde_json::Value,
    _data_version_2: &str,
    _repository_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toForecastRecords")
}

/// ```typescript
/// callback_64_35({ events, ...bucket }): DetailRecord[]
/// ```
pub fn to_forecast_records_callback_64_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_64_35")
}

/// ```typescript
/// callback_66_19(event): DetailRecord
/// ```
pub fn to_forecast_records_callback_64_35_callback_66_19(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_19")
}

/// ```typescript
/// callback_69_5({ component, reference, reason, location }): DetailRecord
/// ```
pub fn to_forecast_records_callback_69_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_5")
}

/// ```typescript
/// readInput(input: Exclude<ForecastToolInput, { kind: "url" }>): string
/// ```
pub fn read_input(_input_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readInput")
}

/// ```typescript
/// prepareGitHubForecast(value: string, fetchPublic: typeof fetch, loadData: () => Promise<ForecastData>, today: string, signal: AbortSignal, includePredictionInputs = false)
/// ```
pub fn prepare_git_hub_forecast(
    _value_1: &str,
    _fetch_public_2: &serde_json::Value,
    _load_data_3: &serde_json::Value,
    _today_4: &str,
    _signal_5: &serde_json::Value,
    _include_prediction_inputs_6: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareGitHubForecast")
}

/// ```typescript
/// boundedResult(report: ForecastReport, version: string, repository?: RepositorySources): ForecastToolResult
/// ```
pub fn bounded_result(
    _report_1: &serde_json::Value,
    _version_2: &str,
    _repository_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "boundedResult")
}

/// ```typescript
/// runForecastTool(input: ForecastToolInput, context: ForecastToolContext, release: ForecastDataRelease, today: string): Promise<ForecastToolResult>
/// ```
pub fn run_forecast_tool(
    _input_1: &serde_json::Value,
    _context_2: &serde_json::Value,
    _release_3: &serde_json::Value,
    _today_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runForecastTool")
}

/// ```typescript
/// loadData()
/// ```
pub fn run_forecast_tool_load_data() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadData")
}

/// ```typescript
/// callback_149_45(file)
/// ```
pub fn run_forecast_tool_load_data_callback_149_45(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_45")
}

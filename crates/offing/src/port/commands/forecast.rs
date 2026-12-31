//! Scaffold for `src/commands/forecast.ts`.

const SOURCE: &str = "src/commands/forecast.ts";

/// ```typescript
/// when(modes)
/// ```
pub fn when(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// when(modes)
/// ```
pub fn when_2(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// when(modes)
/// ```
pub fn when_3(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// when(modes)
/// ```
pub fn when_4(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// when(modes)
/// ```
pub fn when_5(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// when(modes)
/// ```
pub fn when_6(_modes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "when")
}

/// ```typescript
/// forecastModeFailure(modes: ForecastModes, ctx: CommandContext): number | undefined
/// ```
pub fn forecast_mode_failure(
    _modes_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "forecastModeFailure")
}

/// ```typescript
/// forecastMonthsFailure(months: number, ctx: CommandContext): number | undefined
/// ```
pub fn forecast_months_failure(
    _months_1: f64,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "forecastMonthsFailure")
}

/// ```typescript
/// predictionFilter(args: string[], ctx: CommandContext): PredictionConfidence | false | number
/// ```
pub fn prediction_filter(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "predictionFilter")
}

/// ```typescript
/// callback_82_54(value)
/// ```
pub fn prediction_filter_callback_82_54(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_54")
}

/// ```typescript
/// printForecast(forecast: RepositoryForecast, modes: ForecastModes): void
/// ```
pub fn print_forecast(
    _forecast_1: &serde_json::Value,
    _modes_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printForecast")
}

/// ```typescript
/// writeCalendar(file: string, calendar: string, force: boolean, ctx: CommandContext): Promise<number>
/// ```
pub fn write_calendar(
    _file_1: &str,
    _calendar_2: &str,
    _force_3: bool,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "writeCalendar")
}

/// ```typescript
/// run(args, ctx, readOnly = false)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
    _read_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_157_19(arg)
/// ```
pub fn run_callback_157_19(_arg_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_19")
}

/// ```typescript
/// scanOptions(state: Gated)
/// ```
pub fn run_scan_options(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOptions")
}

/// ```typescript
/// callback_160_19(arg)
/// ```
pub fn run_callback_160_19(_arg_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_19")
}

/// ```typescript
/// callback_163_46(state: Gated)
/// ```
pub fn run_callback_163_46(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_46")
}

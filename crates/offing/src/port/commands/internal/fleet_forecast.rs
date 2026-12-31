//! Scaffold for `src/commands/internal/fleet-forecast.ts`.

const SOURCE: &str = "src/commands/internal/fleet-forecast.ts";

/// ```typescript
/// callback_39_65(name)
/// ```
pub fn callback_39_65(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_65")
}

/// ```typescript
/// parse(args: string[])
/// ```
pub fn parse(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parseFlags(args: string[]): Flags
/// ```
pub fn parse_flags(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFlags")
}

/// ```typescript
/// validateModes(values: Flags): void
/// ```
pub fn validate_modes(_values_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateModes")
}

/// ```typescript
/// isLocalRecording(source: string): Promise<boolean>
/// ```
pub fn is_local_recording(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLocalRecording")
}

/// ```typescript
/// callback_80_36()
/// ```
pub fn is_local_recording_callback_80_36() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_36")
}

/// ```typescript
/// defaultOwnersFile(): Promise<string | undefined>
/// ```
pub fn default_owners_file() -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "defaultOwnersFile")
}

/// ```typescript
/// loadRecording(source: string, values: Flags, asOf: string | undefined)
/// ```
pub fn load_recording(
    _source_1: &str,
    _values_2: &serde_json::Value,
    _as_of_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadRecording")
}

/// ```typescript
/// writeOwnerFiles(directory: string, files: Map<string, string>): Promise<void>
/// ```
pub fn write_owner_files(
    _directory_1: &str,
    _files_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeOwnerFiles")
}

/// ```typescript
/// callback_127_42(path)
/// ```
pub fn write_owner_files_callback_127_42(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_42")
}

/// ```typescript
/// callback_128_34()
/// ```
pub fn write_owner_files_callback_128_34() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_34")
}

/// ```typescript
/// publishForecast(forecast: FleetForecast, values: Flags): Promise<void>
/// ```
pub fn publish_forecast(
    _forecast_1: &serde_json::Value,
    _values_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishForecast")
}

/// ```typescript
/// runFleetForecast(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_fleet_forecast(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runFleetForecast")
}

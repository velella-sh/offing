//! Scaffold for `src/onboarding/first-run.ts`.

const SOURCE: &str = "src/onboarding/first-run.ts";

/// ```typescript
/// hasGitHistory(root: string): Promise<boolean>
/// ```
pub fn has_git_history(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasGitHistory")
}

/// ```typescript
/// renderFirstRun(scan: ScanResult, forecast: RepositoryForecast, empty: boolean, history: boolean): string
/// ```
pub fn render_first_run(
    _scan_1: &crate::types::ScanResult,
    _forecast_2: &serde_json::Value,
    _empty_3: bool,
    _history_4: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFirstRun")
}

/// ```typescript
/// callback_32_45({ events })
/// ```
pub fn render_first_run_callback_32_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_45")
}

/// ```typescript
/// runOnboarding(args: readonly string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_onboarding(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runOnboarding")
}

/// ```typescript
/// runFirstForecast(asOf?: string): Promise<number>
/// ```
pub fn run_first_forecast(_as_of_1: Option<&str>) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runFirstForecast")
}

/// ```typescript
/// callback_100_21(entry)
/// ```
pub fn run_first_forecast_callback_100_21(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_21")
}

/// ```typescript
/// printAutopilotPreview(scan: ScanResult): Promise<void>
/// ```
pub fn print_autopilot_preview(_scan_1: &crate::types::ScanResult) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printAutopilotPreview")
}

/// ```typescript
/// callback_113_63()
/// ```
pub fn print_autopilot_preview_callback_113_63() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_63")
}

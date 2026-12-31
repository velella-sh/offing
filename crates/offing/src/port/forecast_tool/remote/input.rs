//! Scaffold for `src/forecast-tool/remote/input.ts`.

const SOURCE: &str = "src/forecast-tool/remote/input.ts";

/// ```typescript
/// readRef(value: string): string
/// ```
pub fn read_ref(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readRef")
}

/// ```typescript
/// callback_23_25(part)
/// ```
pub fn read_ref_callback_23_25(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_25")
}

/// ```typescript
/// parseGitHubForecastInput(value: string): GitHubLocation
/// ```
pub fn parse_git_hub_forecast_input(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGitHubForecastInput")
}

//! Scaffold for `src/fleet-forecast/capture.ts`.

const SOURCE: &str = "src/fleet-forecast/capture.ts";

/// ```typescript
/// ownershipLocations(gitlab: boolean): readonly string[]
/// ```
pub fn ownership_locations(_gitlab_1: bool) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ownershipLocations")
}

/// ```typescript
/// repositoryCodeowners(root: string, gitlab: boolean)
/// ```
pub fn repository_codeowners(
    _root_1: &str,
    _gitlab_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositoryCodeowners")
}

/// ```typescript
/// captureForecast(report: ScanResult, gitlab: boolean): Promise<ForecastCapture>
/// ```
pub fn capture_forecast(
    _report_1: &crate::types::ScanResult,
    _gitlab_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "captureForecast")
}

/// ```typescript
/// byPath(path: string): string[]
/// ```
pub fn capture_forecast_by_path(_path_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "byPath")
}

/// ```typescript
/// callback_30_44({ id, deadline })
/// ```
pub fn capture_forecast_callback_30_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_44")
}

/// ```typescript
/// callback_31_40({ ruleId, deadline, location })
/// ```
pub fn capture_forecast_callback_31_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_40")
}

/// ```typescript
/// callback_35_62({ location })
/// ```
pub fn capture_forecast_callback_35_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_62")
}

/// ```typescript
/// validCodeowner(owner: string): boolean
/// ```
pub fn valid_codeowner(_owner_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validCodeowner")
}

/// ```typescript
/// applyFallbackOwners(repositories: readonly ForecastRepository[], owners: Readonly<Record<string, string>>): ForecastRepository[]
/// ```
pub fn apply_fallback_owners(
    _repositories_1: &[serde_json::Value],
    _owners_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "applyFallbackOwners")
}

/// ```typescript
/// callback_48_27({ host, repository, evidence })
/// ```
pub fn apply_fallback_owners_callback_48_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_27")
}

/// ```typescript
/// assign(matches: string[]): string[]
/// ```
pub fn apply_fallback_owners_callback_48_27_assign(
    _matches_1: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "assign")
}

/// ```typescript
/// callback_56_41(finding)
/// ```
pub fn apply_fallback_owners_callback_48_27_callback_56_41(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_41")
}

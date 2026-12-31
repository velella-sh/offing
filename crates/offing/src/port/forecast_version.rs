//! Scaffold for `src/forecast-version.ts`.

const SOURCE: &str = "src/forecast-version.ts";

/// ```typescript
/// withForecastVersion<T extends object>(finding: T, version: string | undefined): T
/// ```
pub fn with_forecast_version(
    _finding_1: &serde_json::Value,
    _version_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withForecastVersion")
}

/// ```typescript
/// cacheFindingVersion(finding: Finding, detection: object): Finding & CachedVersion
/// ```
pub fn cache_finding_version(
    _finding_1: &crate::types::Finding,
    _detection_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cacheFindingVersion")
}

/// ```typescript
/// publicFinding(finding: Finding): Finding
/// ```
pub fn public_finding(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "publicFinding")
}

/// ```typescript
/// forecastVersion(finding: object): string | undefined
/// ```
pub fn forecast_version(_finding_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "forecastVersion")
}

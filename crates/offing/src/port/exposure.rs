//! Scaffold for `src/exposure.ts`.

const SOURCE: &str = "src/exposure.ts";

/// ```typescript
/// formatLocation(location: SourceLocation): string
/// ```
pub fn format_location(_location_1: &crate::types::SourceLocation) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatLocation")
}

/// ```typescript
/// compareLocations(left: SourceLocation, right: SourceLocation): number
/// ```
pub fn compare_locations(
    _left_1: &crate::types::SourceLocation,
    _right_2: &crate::types::SourceLocation,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareLocations")
}

/// ```typescript
/// exposureFromUsage(finding: Pick<Finding, "location" | "usages" | "impact" | "title" | "dependencyPath">): ExposureResult
/// ```
pub fn exposure_from_usage(_finding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exposureFromUsage")
}

/// ```typescript
/// callback_73_10(usage): ExposureLocation
/// ```
pub fn exposure_from_usage_callback_73_10(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_10")
}

/// ```typescript
/// callback_77_32(location)
/// ```
pub fn exposure_from_usage_callback_77_32(
    _location_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_32")
}

/// ```typescript
/// rankByExposure(findings: readonly Finding[]): Finding[]
/// ```
pub fn rank_by_exposure(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "rankByExposure")
}

/// ```typescript
/// callback_117_10(finding)
/// ```
pub fn rank_by_exposure_callback_117_10(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_117_10")
}

/// ```typescript
/// callback_119_7({ finding: a, state: left }, { finding: b, state: right })
/// ```
pub fn rank_by_exposure_callback_119_7(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_7")
}

/// ```typescript
/// callback_125_10({ finding })
/// ```
pub fn rank_by_exposure_callback_125_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_10")
}

/// ```typescript
/// selectByExposure(findings: readonly Finding[], showAll = false): { shown: Finding[]; omitted: number }
/// ```
pub fn select_by_exposure(
    _findings_1: &[crate::types::Finding],
    _show_all_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectByExposure")
}

/// ```typescript
/// callback_131_50(finding)
/// ```
pub fn select_by_exposure_callback_131_50(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_50")
}

/// ```typescript
/// omissionNote(omitted: number): string
/// ```
pub fn omission_note(_omitted_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "omissionNote")
}

/// ```typescript
/// git(root: string, args: string[]): string | undefined
/// ```
pub fn git(_root_1: &str, _args_2: &[String]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// dayNumber(day: string): number
/// ```
pub fn day_number(_day_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "dayNumber")
}

/// ```typescript
/// introducedOn(root: string, path: string, line: number | undefined): { day: string } | { reason: string }
/// ```
pub fn introduced_on(
    _root_1: &str,
    _path_2: &str,
    _line_3: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "introducedOn")
}

/// ```typescript
/// callback_175_10(entry)
/// ```
pub fn introduced_on_callback_175_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_10")
}

/// ```typescript
/// exposureTimeline(finding: Pick<Finding, "deadline" | "location">, root: string, today: string): ExposureTimeline
/// ```
pub fn exposure_timeline(
    _finding_1: &serde_json::Value,
    _root_2: &str,
    _today_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exposureTimeline")
}

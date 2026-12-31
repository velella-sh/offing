//! Scaffold for `src/sbom/vex.ts`.

const SOURCE: &str = "src/sbom/vex.ts";

/// ```typescript
/// formatLocation(location: { path: string; line?: number }): string
/// ```
pub fn format_location(_location_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatLocation")
}

/// ```typescript
/// vulnerabilityIds(finding: Finding): string[]
/// ```
pub fn vulnerability_ids(_finding_1: &crate::types::Finding) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "vulnerabilityIds")
}

/// ```typescript
/// callback_24_51(left, right)
/// ```
pub fn vulnerability_ids_callback_24_51(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_51")
}

/// ```typescript
/// analysis(result: ExposureResult): JsonObject
/// ```
pub fn analysis(_result_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analysis")
}

/// ```typescript
/// statement(finding: Finding, id: string, result: ExposureResult): JsonObject
/// ```
pub fn statement(
    _finding_1: &crate::types::Finding,
    _id_2: &str,
    _result_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "statement")
}

/// ```typescript
/// callback_47_38(location)
/// ```
pub fn statement_callback_47_38(
    _location_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_38")
}

/// ```typescript
/// exportVex(findings: readonly Finding[], options: ExportVexOptions = {}): JsonObject
/// ```
pub fn export_vex(
    _findings_1: &[crate::types::Finding],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exportVex")
}

/// ```typescript
/// callback_63_24(left, right)
/// ```
pub fn export_vex_callback_63_24(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_24")
}

/// ```typescript
/// callback_65_42(finding)
/// ```
pub fn export_vex_callback_65_42(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_42")
}

/// ```typescript
/// callback_67_42(id)
/// ```
pub fn export_vex_callback_65_42_callback_67_42(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_42")
}

//! Scaffold for `src/engine/report.ts`.

const SOURCE: &str = "src/engine/report.ts";

/// ```typescript
/// renderMultiScanText(scan: MultiScanResult): string
/// ```
pub fn render_multi_scan_text(
    _scan_1: &crate::types::MultiScanResult,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMultiScanText")
}

/// ```typescript
/// callback_20_5(project)
/// ```
pub fn render_multi_scan_text_callback_20_5(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_5")
}

/// ```typescript
/// buildScanResult(report: ScanReport): Promise<ScanResult>
/// ```
pub fn build_scan_result(
    _report_1: &serde_json::Value,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "buildScanResult")
}

/// ```typescript
/// coverageOf(report: ScanReport): Promise<ScanCoverage | undefined>
/// ```
pub fn coverage_of(
    _report_1: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::ScanCoverage>> {
    crate::stub(SOURCE, "coverageOf")
}

/// ```typescript
/// callback_63_51(finding)
/// ```
pub fn coverage_of_callback_63_51(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_51")
}

/// ```typescript
/// callback_63_89(left, right)
/// ```
pub fn coverage_of_callback_63_89(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_89")
}

/// ```typescript
/// callback_66_45(left, right)
/// ```
pub fn coverage_of_callback_66_45(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_45")
}

/// ```typescript
/// callback_67_59(reference)
/// ```
pub fn coverage_of_callback_67_59(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_59")
}

/// ```typescript
/// callback_68_9(left, right)
/// ```
pub fn coverage_of_callback_68_9(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_9")
}

/// ```typescript
/// callback_75_27(reference)
/// ```
pub fn coverage_of_callback_75_27(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_27")
}

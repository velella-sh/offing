//! Scaffold for `src/conformance/index.ts`.

const SOURCE: &str = "src/conformance/index.ts";

/// ```typescript
/// new(detectorId: string, fixtureName: string, guarantee: string, detail: string)
/// ```
pub fn conformance_error_new(
    _detector_id_1: &str,
    _fixture_name_2: &str,
    _guarantee_3: &str,
    _detail_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// run({ detector, fixture })
/// ```
pub fn run(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// runDetectorConformance({
///   detector,
///   fixtures,
///   checks = [],
/// }: DetectorConformanceOptions): Promise<void>
/// ```
pub fn run_detector_conformance(_binding_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "runDetectorConformance")
}

//! Scaffold for `src/demo.ts`.

const SOURCE: &str = "src/demo.ts";

/// ```typescript
/// scanDemo(detectors: readonly Detector[] = builtInDetectors): Promise<ScanResult>
/// ```
pub fn scan_demo(
    _detectors_1: Option<&[serde_json::Value]>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanDemo")
}

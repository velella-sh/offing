//! Scaffold for `src/scan-request.ts`.

const SOURCE: &str = "src/scan-request.ts";

/// ```typescript
/// runScanRequest(request: ScanRequest): Promise<ScanRequestOutcome>
/// ```
pub fn run_scan_request(_request_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runScanRequest")
}

/// ```typescript
/// scanRequestInput(request: ScanRequest): Promise<ScanResult>
/// ```
pub fn scan_request_input(
    _request_1: &serde_json::Value,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanRequestInput")
}

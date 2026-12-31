//! Scaffold for `src/export/portal.ts`.

const SOURCE: &str = "src/export/portal.ts";

/// ```typescript
/// emptyCounts(): PortalSeverityCounts
/// ```
pub fn empty_counts() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyCounts")
}

/// ```typescript
/// callback_33_48(severity)
/// ```
pub fn empty_counts_callback_33_48(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_48")
}

/// ```typescript
/// exportPortal(inputs: readonly PortalServiceInput[]): PortalCatalog
/// ```
pub fn export_portal(_inputs_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exportPortal")
}

/// ```typescript
/// callback_42_10(input): PortalService
/// ```
pub fn export_portal_callback_42_10(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_10")
}

/// ```typescript
/// callback_57_11(left, right)
/// ```
pub fn export_portal_callback_57_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_11")
}

/// ```typescript
/// portalReportLink(scannedPath: string, reportBaseUrl?: string): string
/// ```
pub fn portal_report_link(
    _scanned_path_1: &str,
    _report_base_url_2: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "portalReportLink")
}

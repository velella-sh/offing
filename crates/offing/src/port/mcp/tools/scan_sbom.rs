//! Scaffold for `src/mcp/tools/scan-sbom.ts`.

const SOURCE: &str = "src/mcp/tools/scan-sbom.ts";

/// ```typescript
/// registerScanSbom(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_scan_sbom(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerScanSbom")
}

/// ```typescript
/// callback_19_17(path)
/// ```
pub fn register_scan_sbom_callback_19_17(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_17")
}

/// ```typescript
/// handler(_context, { sbom_path, repository_path })
/// ```
pub fn register_scan_sbom_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

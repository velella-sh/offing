//! Scaffold for `src/mcp/tools/scan-repository.ts`.

const SOURCE: &str = "src/mcp/tools/scan-repository.ts";

/// ```typescript
/// registerScanRepository(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_scan_repository(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerScanRepository")
}

/// ```typescript
/// handler(context, { repository_path, baseline })
/// ```
pub fn register_scan_repository_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

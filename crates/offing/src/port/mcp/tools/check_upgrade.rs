//! Scaffold for `src/mcp/tools/check-upgrade.ts`.

const SOURCE: &str = "src/mcp/tools/check-upgrade.ts";

/// ```typescript
/// registerCheckUpgrade(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_check_upgrade(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerCheckUpgrade")
}

/// ```typescript
/// handler(_context, { path, target })
/// ```
pub fn register_check_upgrade_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

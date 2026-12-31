//! Scaffold for `src/mcp/tools/simulate-upgrade.ts`.

const SOURCE: &str = "src/mcp/tools/simulate-upgrade.ts";

/// ```typescript
/// registerSimulateUpgrade(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_simulate_upgrade(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerSimulateUpgrade")
}

/// ```typescript
/// handler(_context, { repository_path, targets, months, as_of, effort })
/// ```
pub fn register_simulate_upgrade_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

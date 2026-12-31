//! Scaffold for `src/mcp/registry.ts`.

const SOURCE: &str = "src/mcp/registry.ts";

/// ```typescript
/// registerMcpTools(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_mcp_tools(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerMcpTools")
}

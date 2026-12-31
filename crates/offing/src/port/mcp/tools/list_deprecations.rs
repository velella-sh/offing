//! Scaffold for `src/mcp/tools/list-deprecations.ts`.

const SOURCE: &str = "src/mcp/tools/list-deprecations.ts";

/// ```typescript
/// registerListDeprecations(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_list_deprecations(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerListDeprecations")
}

/// ```typescript
/// handler(context, { repository_path })
/// ```
pub fn register_list_deprecations_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

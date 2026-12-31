//! Scaffold for `src/mcp/tools/explain-deprecation.ts`.

const SOURCE: &str = "src/mcp/tools/explain-deprecation.ts";

/// ```typescript
/// registerExplainDeprecation(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_explain_deprecation(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerExplainDeprecation")
}

/// ```typescript
/// handler(context, { finding_id, repository_path })
/// ```
pub fn register_explain_deprecation_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

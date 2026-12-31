//! Scaffold for `src/mcp/tools/check-snippet.ts`.

const SOURCE: &str = "src/mcp/tools/check-snippet.ts";

/// ```typescript
/// registerCheckSnippet(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_check_snippet(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerCheckSnippet")
}

/// ```typescript
/// handler(_context, { path, content, project })
/// ```
pub fn register_check_snippet_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

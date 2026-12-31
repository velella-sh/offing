//! Scaffold for `src/mcp/tools/stack-context.ts`.

const SOURCE: &str = "src/mcp/tools/stack-context.ts";

/// ```typescript
/// registerStackContext(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_stack_context(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerStackContext")
}

/// ```typescript
/// handler(_context, { repository_path })
/// ```
pub fn register_stack_context_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

/// ```typescript
/// callback_35_5(uri)
/// ```
pub fn register_stack_context_callback_35_5(
    _uri_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_5")
}

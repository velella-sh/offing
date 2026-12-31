//! Scaffold for `src/mcp/tools/image-lineage.ts`.

const SOURCE: &str = "src/mcp/tools/image-lineage.ts";

/// ```typescript
/// registerImageLineage(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_image_lineage(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerImageLineage")
}

/// ```typescript
/// handler(context, { repository_path })
/// ```
pub fn register_image_lineage_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

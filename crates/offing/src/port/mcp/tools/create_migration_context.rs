//! Scaffold for `src/mcp/tools/create-migration-context.ts`.

const SOURCE: &str = "src/mcp/tools/create-migration-context.ts";

/// ```typescript
/// registerCreateMigrationContext(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_create_migration_context(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerCreateMigrationContext")
}

/// ```typescript
/// handler(context, { finding_id, repository_path })
/// ```
pub fn register_create_migration_context_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

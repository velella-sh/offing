//! Scaffold for `src/mcp/tools/plan-migrations.ts`.

const SOURCE: &str = "src/mcp/tools/plan-migrations.ts";

/// ```typescript
/// registerPlanMigrations(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_plan_migrations(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerPlanMigrations")
}

/// ```typescript
/// handler(context, { repository_path })
/// ```
pub fn register_plan_migrations_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

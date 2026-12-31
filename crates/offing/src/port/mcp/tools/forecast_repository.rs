//! Scaffold for `src/mcp/tools/forecast-repository.ts`.

const SOURCE: &str = "src/mcp/tools/forecast-repository.ts";

/// ```typescript
/// registerForecastRepository(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_forecast_repository(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerForecastRepository")
}

/// ```typescript
/// handler(context, { repository_path, months, as_of })
/// ```
pub fn register_forecast_repository_handler(
    _context_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handler")
}

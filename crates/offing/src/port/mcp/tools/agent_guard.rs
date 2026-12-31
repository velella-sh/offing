//! Scaffold for `src/mcp/tools/agent-guard.ts`.

const SOURCE: &str = "src/mcp/tools/agent-guard.ts";

/// ```typescript
/// registerAgentGuard(server: McpServer): void
/// ```
pub fn register_agent_guard(_server_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerAgentGuard")
}

/// ```typescript
/// callback_20_5(input)
/// ```
pub fn register_agent_guard_callback_20_5(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_5")
}

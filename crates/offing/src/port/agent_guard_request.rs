//! Scaffold for `src/agent-guard-request.ts`.

const SOURCE: &str = "src/agent-guard-request.ts";

/// ```typescript
/// agentGuardRequestSchema(): Record<string, unknown>
/// ```
pub fn agent_guard_request_schema() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "agentGuardRequestSchema")
}

/// ```typescript
/// parseAgentGuardRequest(request: unknown): AgentGuardRequest
/// ```
pub fn parse_agent_guard_request(
    _request_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAgentGuardRequest")
}

//! Scaffold for `src/mcp-server.ts`.

const SOURCE: &str = "src/mcp-server.ts";

/// ```typescript
/// startMcpServer(): Promise<void>
/// ```
pub fn start_mcp_server() -> crate::StubResult<()> {
    crate::stub(SOURCE, "startMcpServer")
}

/// ```typescript
/// callback_9_63()
/// ```
pub fn start_mcp_server_callback_9_63() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_9_63")
}

/// ```typescript
/// callback_11_14()
/// ```
pub fn start_mcp_server_callback_11_14() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_14")
}

/// ```typescript
/// onerror(error)
/// ```
pub fn start_mcp_server_onerror(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onerror")
}

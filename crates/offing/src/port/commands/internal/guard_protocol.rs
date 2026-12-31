//! Scaffold for `src/commands/internal/guard-protocol.ts`.

const SOURCE: &str = "src/commands/internal/guard-protocol.ts";

/// ```typescript
/// readRequest(stream: NodeJS.ReadableStream): Promise<unknown>
/// ```
pub fn read_request(_stream_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRequest")
}

/// ```typescript
/// runGuardProtocol(ctx: CommandContext): Promise<number>
/// ```
pub fn run_guard_protocol(_ctx_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runGuardProtocol")
}

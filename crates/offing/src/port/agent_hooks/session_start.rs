//! Scaffold for `src/agent-hooks/session-start.ts`.

const SOURCE: &str = "src/agent-hooks/session-start.ts";

/// ```typescript
/// envelope(host: string | undefined, context: string): object | undefined
/// ```
pub fn envelope(
    _host_1: Option<&str>,
    _context_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "envelope")
}

/// ```typescript
/// runSessionStart(args: readonly string[], read: () => Promise<string>): Promise<number>
/// ```
pub fn run_session_start(
    _args_1: &[String],
    _read_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runSessionStart")
}

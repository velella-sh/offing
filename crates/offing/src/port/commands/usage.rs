//! Scaffold for `src/commands/usage.ts`.

const SOURCE: &str = "src/commands/usage.ts";

/// ```typescript
/// parse(args: string[])
/// ```
pub fn parse(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// runSummary(file: string | undefined, json: boolean): Promise<number>
/// ```
pub fn run_summary(_file_1: Option<&str>, _json_2: bool) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runSummary")
}

/// ```typescript
/// runSession(sessionId: string, format: string, ctx: CommandContext): Promise<number>
/// ```
pub fn run_session(
    _session_id_1: &str,
    _format_2: &str,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runSession")
}

/// ```typescript
/// callback_42_38(candidate)
/// ```
pub fn run_session_callback_42_38(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_38")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

//! Scaffold for `src/commands/report-issue.ts`.

const SOURCE: &str = "src/commands/report-issue.ts";

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

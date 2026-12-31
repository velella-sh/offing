//! Scaffold for `src/commands/new-fixtures.ts`.

const SOURCE: &str = "src/commands/new-fixtures.ts";

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

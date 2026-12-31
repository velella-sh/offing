//! Scaffold for `src/commands/config.ts`.

const SOURCE: &str = "src/commands/config.ts";

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_13_34(argument)
/// ```
pub fn run_callback_13_34(_argument_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_34")
}

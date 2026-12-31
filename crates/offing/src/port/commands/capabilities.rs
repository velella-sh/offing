//! Scaffold for `src/commands/capabilities.ts`.

const SOURCE: &str = "src/commands/capabilities.ts";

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
/// callback_12_50(state)
/// ```
pub fn run_callback_12_50(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_50")
}

//! Scaffold for `src/commands/dependabot-config.ts`.

const SOURCE: &str = "src/commands/dependabot-config.ts";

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
/// callback_20_55(state)
/// ```
pub fn run_callback_20_55(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_55")
}

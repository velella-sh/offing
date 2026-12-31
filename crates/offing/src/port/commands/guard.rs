//! Scaffold for `src/commands/guard.ts`.

const SOURCE: &str = "src/commands/guard.ts";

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
/// callback_23_76({ config })
/// ```
pub fn run_callback_23_76(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_76")
}

/// ```typescript
/// report(output)
/// ```
pub fn run_callback_23_76_report(
    _output_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "report")
}

//! Scaffold for `src/commands/hook.ts`.

const SOURCE: &str = "src/commands/hook.ts";

/// ```typescript
/// run(args)
/// ```
pub fn run(_args_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

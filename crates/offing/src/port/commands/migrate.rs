//! Scaffold for `src/commands/migrate.ts`.

const SOURCE: &str = "src/commands/migrate.ts";

/// ```typescript
/// adapter(command: string | undefined, driver: string | undefined, replay: string | undefined)
/// ```
pub fn adapter(
    _command_1: Option<&str>,
    _driver_2: Option<&str>,
    _replay_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "adapter")
}

/// ```typescript
/// argumentsFor(args: string[])
/// ```
pub fn arguments_for(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "argumentsFor")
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

/// ```typescript
/// callback_84_27(outcome)
/// ```
pub fn run_callback_84_27(_outcome_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_27")
}

//! Scaffold for `src/commands/verify.ts`.

const SOURCE: &str = "src/commands/verify.ts";

/// ```typescript
/// unknownFlag(args: readonly string[]): string | undefined
/// ```
pub fn unknown_flag(_args_1: &[String]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "unknownFlag")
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
/// callback_33_19(arg)
/// ```
pub fn run_callback_33_19(_arg_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_19")
}

/// ```typescript
/// callback_34_44(state)
/// ```
pub fn run_callback_34_44(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_44")
}

/// ```typescript
/// callback_40_48()
/// ```
pub fn run_callback_34_44_callback_40_48() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_48")
}

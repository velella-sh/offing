//! Scaffold for `src/commands/doctor.ts`.

const SOURCE: &str = "src/commands/doctor.ts";

/// ```typescript
/// doctorCi(state: Gated, ctx: CommandContext): Promise<number>
/// ```
pub fn doctor_ci(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "doctorCi")
}

/// ```typescript
/// callback_13_26(value)
/// ```
pub fn doctor_ci_callback_13_26(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_26")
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
/// callback_45_44(state)
/// ```
pub fn run_callback_45_44(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_44")
}

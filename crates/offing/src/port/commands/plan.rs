//! Scaffold for `src/commands/plan.ts`.

const SOURCE: &str = "src/commands/plan.ts";

/// ```typescript
/// planUsage(): string
/// ```
pub fn plan_usage() -> crate::StubResult<String> {
    crate::stub(SOURCE, "planUsage")
}

/// ```typescript
/// planWaveFlag(state: Gated, ctx: CommandContext): number | { readonly wave: number | undefined }
/// ```
pub fn plan_wave_flag(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planWaveFlag")
}

/// ```typescript
/// callback_20_52(argument)
/// ```
pub fn plan_wave_flag_callback_20_52(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_52")
}

/// ```typescript
/// planWaveRangeFailure(plan: Plan, wave: number | undefined, ctx: CommandContext): number | undefined
/// ```
pub fn plan_wave_range_failure(
    _plan_1: &crate::types::Plan,
    _wave_2: Option<f64>,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "planWaveRangeFailure")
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
/// callback_56_42(state)
/// ```
pub fn run_callback_56_42(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_42")
}

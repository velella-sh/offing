//! Scaffold for `src/commands/diff.ts`.

const SOURCE: &str = "src/commands/diff.ts";

/// ```typescript
/// validateModes(state: Gated): "replay" | "patch" | "refs"
/// ```
pub fn validate_modes(_state_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "validateModes")
}

/// ```typescript
/// has(flag: string)
/// ```
pub fn validate_modes_has(_flag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "has")
}

/// ```typescript
/// requiredValue(state: Gated, flag: string): string
/// ```
pub fn required_value(_state_1: &serde_json::Value, _flag_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "requiredValue")
}

/// ```typescript
/// integer(state: Gated, flag: string, fallback: number, max: number): number
/// ```
pub fn integer(
    _state_1: &serde_json::Value,
    _flag_2: &str,
    _fallback_3: f64,
    _max_4: f64,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "integer")
}

/// ```typescript
/// replayHistory(state: Gated, ctx: CommandContext): Promise<number>
/// ```
pub fn replay_history(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "replayHistory")
}

/// ```typescript
/// callback_68_21(threshold)
/// ```
pub fn replay_history_callback_68_21(
    _threshold_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_21")
}

/// ```typescript
/// reviewInput(state: Gated, ctx: CommandContext): Promise<number>
/// ```
pub fn review_input(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "reviewInput")
}

/// ```typescript
/// mergeInput(base: string, head: string): Promise<MergeRefs>
/// ```
pub fn merge_input(_base_1: &str, _head_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeInput")
}

/// ```typescript
/// reviewRefRange(state: Gated, ctx: CommandContext, range: string): Promise<number>
/// ```
pub fn review_ref_range(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
    _range_3: &str,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "reviewRefRange")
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
/// callback_162_42(state)
/// ```
pub fn run_callback_162_42(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_42")
}

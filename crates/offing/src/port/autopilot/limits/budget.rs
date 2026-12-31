//! Scaffold for `src/autopilot/limits/budget.ts`.

const SOURCE: &str = "src/autopilot/limits/budget.ts";

/// ```typescript
/// createBudget(budget: AutopilotConfig["budget"], now = () => performance.now(), started = now(), used: BudgetUsage = { turns: 0, tokens: 0, costCents: 0 })
/// ```
pub fn create_budget(
    _budget_1: &serde_json::Value,
    _now_2: Option<&serde_json::Value>,
    _started_3: Option<&serde_json::Value>,
    _used_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createBudget")
}

/// ```typescript
/// callback_13_9()
/// ```
pub fn create_budget_callback_13_9() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_9")
}

/// ```typescript
/// timeLeft()
/// ```
pub fn create_budget_time_left() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "timeLeft")
}

/// ```typescript
/// begin(): Admission
/// ```
pub fn create_budget_begin() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "begin")
}

/// ```typescript
/// check(usage: BudgetUsage)
/// ```
pub fn create_budget_begin_check(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// finish(usage)
/// ```
pub fn create_budget_begin_finish(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// checkTurn(usage: BudgetUsage, runTimeLeft: number, turnElapsed: number, remaining: Limits, turn: Limits): Stop | null
/// ```
pub fn check_turn(
    _usage_1: &serde_json::Value,
    _run_time_left_2: f64,
    _turn_elapsed_3: f64,
    _remaining_4: &serde_json::Value,
    _turn_5: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "checkTurn")
}

/// ```typescript
/// callback_67_21(key)
/// ```
pub fn check_turn_callback_67_21(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_21")
}

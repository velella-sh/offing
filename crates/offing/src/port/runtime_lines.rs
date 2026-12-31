//! Scaffold for `src/runtime-lines.ts`.

const SOURCE: &str = "src/runtime-lines.ts";

/// ```typescript
/// lineLabel(id: string): string
/// ```
pub fn line_label(_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lineLabel")
}

/// ```typescript
/// runtimeSchedule(key: RuntimeScheduleKey, asOf: string): Promise<RuntimeSchedule>
/// ```
pub fn runtime_schedule(
    _key_1: &serde_json::Value,
    _as_of_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeSchedule")
}

/// ```typescript
/// callback_58_13(rule)
/// ```
pub fn runtime_schedule_callback_58_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_13")
}

/// ```typescript
/// callback_59_13(rule)
/// ```
pub fn runtime_schedule_callback_59_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_13")
}

/// ```typescript
/// callback_60_10(rule)
/// ```
pub fn runtime_schedule_callback_60_10(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_10")
}

/// ```typescript
/// callback_62_34(line)
/// ```
pub fn runtime_schedule_callback_62_34(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_34")
}

/// ```typescript
/// lineSupported(line: RuntimeLine, day: string): boolean
/// ```
pub fn line_supported(_line_1: &serde_json::Value, _day_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "lineSupported")
}

/// ```typescript
/// withinPickHorizon(runtime: string, ruleId: string, asOf: string): Promise<boolean | undefined>
/// ```
pub fn within_pick_horizon(
    _runtime_1: &str,
    _rule_id_2: &str,
    _as_of_3: &str,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "withinPickHorizon")
}

/// ```typescript
/// callback_102_13(rule)
/// ```
pub fn within_pick_horizon_callback_102_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_13")
}

/// ```typescript
/// callback_103_10(rule)
/// ```
pub fn within_pick_horizon_callback_103_10(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_10")
}

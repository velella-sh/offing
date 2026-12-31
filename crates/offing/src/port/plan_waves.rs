//! Scaffold for `src/plan-waves.ts`.

const SOURCE: &str = "src/plan-waves.ts";

/// ```typescript
/// callback_5_49(severity, index)
/// ```
pub fn callback_5_49(
    _severity_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_5_49")
}

/// ```typescript
/// scheduleWaves(items: Array<{ id: string; touches: string[]; severity: Severity }>): string[][]
/// ```
pub fn schedule_waves(_items_1: &[serde_json::Value]) -> crate::StubResult<Vec<Vec<String>>> {
    crate::stub(SOURCE, "scheduleWaves")
}

/// ```typescript
/// callback_16_5(left, right)
/// ```
pub fn schedule_waves_callback_16_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_5")
}

/// ```typescript
/// callback_26_34(used)
/// ```
pub fn schedule_waves_callback_26_34(
    _used_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_34")
}

/// ```typescript
/// callback_26_61(path)
/// ```
pub fn schedule_waves_callback_26_34_callback_26_61(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_61")
}

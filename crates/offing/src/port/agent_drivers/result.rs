//! Scaffold for `src/agent-drivers/result.ts`.

const SOURCE: &str = "src/agent-drivers/result.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// numberOrNull(value: unknown, integer = true): number | null
/// ```
pub fn number_or_null(
    _value_1: &serde_json::Value,
    _integer_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "numberOrNull")
}

/// ```typescript
/// nullableMetric(value: unknown, integer = true): boolean
/// ```
pub fn nullable_metric(
    _value_1: &serde_json::Value,
    _integer_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nullableMetric")
}

/// ```typescript
/// status(value: unknown): boolean
/// ```
pub fn status(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "status")
}

/// ```typescript
/// exactKeys(value: Record<string, unknown>, keys: readonly string[]): boolean
/// ```
pub fn exact_keys(_value_1: &serde_json::Value, _keys_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exactKeys")
}

/// ```typescript
/// callback_28_66(key)
/// ```
pub fn exact_keys_callback_28_66(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_66")
}

/// ```typescript
/// validUsage(value: unknown): boolean
/// ```
pub fn valid_usage(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validUsage")
}

/// ```typescript
/// validDriver(value: unknown): boolean
/// ```
pub fn valid_driver(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validDriver")
}

/// ```typescript
/// validPath(value: unknown): value is string
/// ```
pub fn valid_path(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validPath")
}

/// ```typescript
/// callback_57_28(part)
/// ```
pub fn valid_path_callback_57_28(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_28")
}

/// ```typescript
/// validPaths(value: unknown): value is string[]
/// ```
pub fn valid_paths(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validPaths")
}

/// ```typescript
/// isAgentResult(value: unknown): value is AgentResult
/// ```
pub fn is_agent_result(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAgentResult")
}

/// ```typescript
/// checkedResult(value: unknown): AgentResult
/// ```
pub fn checked_result(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedResult")
}

/// ```typescript
/// readJsonFile(path: string, limit: number): Promise<unknown>
/// ```
pub fn read_json_file(_path_1: &str, _limit_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJsonFile")
}

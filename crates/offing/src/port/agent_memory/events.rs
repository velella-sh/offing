//! Scaffold for `src/agent-memory/events.ts`.

const SOURCE: &str = "src/agent-memory/events.ts";

/// ```typescript
/// digest(...parts: string[]): string
/// ```
pub fn digest(_parts_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// matches(value: unknown, pattern: RegExp): boolean
/// ```
pub fn matches(
    _value_1: &serde_json::Value,
    _pattern_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// validDependency(value: unknown): boolean
/// ```
pub fn valid_dependency(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validDependency")
}

/// ```typescript
/// callback_45_51(key)
/// ```
pub fn valid_dependency_callback_45_51(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_51")
}

/// ```typescript
/// validAction(event: Record<string, unknown>): boolean
/// ```
pub fn valid_action(_event_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validAction")
}

/// ```typescript
/// callback_52_54(outcome)
/// ```
pub fn valid_action_callback_52_54(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_54")
}

/// ```typescript
/// isAgentEvent(value: unknown): value is AgentEvent
/// ```
pub fn is_agent_event(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAgentEvent")
}

/// ```typescript
/// callback_57_51(key)
/// ```
pub fn is_agent_event_callback_57_51(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_51")
}

/// ```typescript
/// callback_60_63(field)
/// ```
pub fn is_agent_event_callback_60_63(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_63")
}

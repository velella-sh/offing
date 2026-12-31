//! Scaffold for `src/agent-memory/suggestions.ts`.

const SOURCE: &str = "src/agent-memory/suggestions.ts";

/// ```typescript
/// isRule(value: unknown): value is Rule
/// ```
pub fn is_rule(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRule")
}

/// ```typescript
/// currentVerdicts(ruleIds: readonly string[]): Promise<Map<string, RuleVerdict>>
/// ```
pub fn current_verdicts(_rule_ids_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "currentVerdicts")
}

/// ```typescript
/// callback_43_69()
/// ```
pub fn current_verdicts_callback_43_69() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_69")
}

/// ```typescript
/// suggestions(root: string, options: SuggestOptions = {}): Promise<{ suggestions: Suggestion[]; malformed: number }>
/// ```
pub fn suggestions(
    _root_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "suggestions")
}

/// ```typescript
/// callback_78_5(event): event is AgentEvent & { dependency: AgentDependency }
/// ```
pub fn suggestions_callback_78_5(_event_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_78_5")
}

/// ```typescript
/// callback_81_76(event)
/// ```
pub fn suggestions_callback_81_76(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_76")
}

/// ```typescript
/// callback_99_15(a, b)
/// ```
pub fn suggestions_callback_99_15(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_15")
}

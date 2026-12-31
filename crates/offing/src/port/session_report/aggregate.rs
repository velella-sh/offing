//! Scaffold for `src/session-report/aggregate.ts`.

const SOURCE: &str = "src/session-report/aggregate.ts";

/// ```typescript
/// time(event: AgentEvent): number
/// ```
pub fn time(_event_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "time")
}

/// ```typescript
/// sessionEvents(input: SessionInput)
/// ```
pub fn session_events(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sessionEvents")
}

/// ```typescript
/// callback_22_13(event)
/// ```
pub fn session_events_callback_22_13(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_13")
}

/// ```typescript
/// callback_23_11(a, b)
/// ```
pub fn session_events_callback_23_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_11")
}

/// ```typescript
/// checkCounts(events: readonly AgentEvent[]): SessionReport["checks"]
/// ```
pub fn check_counts(_events_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkCounts")
}

/// ```typescript
/// count(wanted: AgentOutcome)
/// ```
pub fn check_counts_count(_wanted_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "count")
}

/// ```typescript
/// callback_41_72(outcome)
/// ```
pub fn check_counts_count_callback_41_72(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_72")
}

/// ```typescript
/// ruleStates(events: readonly AgentEvent[]): Map<string, RuleState>
/// ```
pub fn rule_states(_events_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ruleStates")
}

/// ```typescript
/// aggregateSession(input: SessionInput): SessionReport
/// ```
pub fn aggregate_session(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "aggregateSession")
}

/// ```typescript
/// callback_76_11([a], [b])
/// ```
pub fn aggregate_session_callback_76_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_11")
}

/// ```typescript
/// callback_77_10([ruleId, state])
/// ```
pub fn aggregate_session_callback_77_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_10")
}

/// ```typescript
/// callback_92_35(event)
/// ```
pub fn aggregate_session_callback_92_35(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_35")
}

/// ```typescript
/// callback_97_33(total, rule)
/// ```
pub fn aggregate_session_callback_97_33(
    _total_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_33")
}

/// ```typescript
/// callback_98_33(rule)
/// ```
pub fn aggregate_session_callback_98_33(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_33")
}

/// ```typescript
/// callback_99_36(rule)
/// ```
pub fn aggregate_session_callback_99_36(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_36")
}

/// ```typescript
/// callback_100_31(rule)
/// ```
pub fn aggregate_session_callback_100_31(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_31")
}

/// ```typescript
/// callback_103_42(event)
/// ```
pub fn aggregate_session_callback_103_42(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_42")
}

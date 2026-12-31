//! Scaffold for `src/required-check-readiness/audit.ts`.

const SOURCE: &str = "src/required-check-readiness/audit.ts";

/// ```typescript
/// mapping(value: unknown): Mapping
/// ```
pub fn mapping(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mapping")
}

/// ```typescript
/// owns(object: Mapping, name: string): boolean
/// ```
pub fn owns(_object_1: &serde_json::Value, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "owns")
}

/// ```typescript
/// writes(input: unknown): boolean
/// ```
pub fn writes(_input_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "writes")
}

/// ```typescript
/// events(value: unknown): Mapping
/// ```
pub fn events(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "events")
}

/// ```typescript
/// callback_44_20(item): item is string
/// ```
pub fn events_callback_44_20(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_44_20")
}

/// ```typescript
/// callback_44_76(event)
/// ```
pub fn events_callback_44_76(_event_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_76")
}

/// ```typescript
/// hasTriggerFilter(value: unknown): boolean
/// ```
pub fn has_trigger_filter(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasTriggerFilter")
}

/// ```typescript
/// callback_51_20(key)
/// ```
pub fn has_trigger_filter_callback_51_20(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_20")
}

/// ```typescript
/// contexts({ path, source }: WorkflowSource): CheckContext[] | undefined
/// ```
pub fn contexts(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "contexts")
}

/// ```typescript
/// callback_66_35([id, value])
/// ```
pub fn contexts_callback_66_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_35")
}

/// ```typescript
/// risksFor(context: CheckContext, queue: boolean | null): ReadinessRisk[]
/// ```
pub fn risks_for(
    _context_1: &serde_json::Value,
    _queue_2: Option<bool>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "risksFor")
}

/// ```typescript
/// callback_92_25([code, present])
/// ```
pub fn risks_for_callback_92_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_25")
}

/// ```typescript
/// auditRequiredChecks(workflows: readonly WorkflowSource[], rules: RulesEvidence)
/// ```
pub fn audit_required_checks(
    _workflows_1: &[serde_json::Value],
    _rules_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "auditRequiredChecks")
}

/// ```typescript
/// callback_98_11(a, b)
/// ```
pub fn audit_required_checks_callback_98_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_11")
}

/// ```typescript
/// callback_99_14(workflow)
/// ```
pub fn audit_required_checks_callback_99_14(
    _workflow_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_14")
}

/// ```typescript
/// callback_106_40({ name })
/// ```
pub fn audit_required_checks_callback_106_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_40")
}

/// ```typescript
/// callback_108_36(context)
/// ```
pub fn audit_required_checks_callback_108_36(
    _context_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_36")
}

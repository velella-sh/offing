//! Scaffold for `src/lifecycle-event.ts`.

const SOURCE: &str = "src/lifecycle-event.ts";

/// ```typescript
/// isSupportPhaseMilestone(event: LifecycleEvent): boolean
/// ```
pub fn is_support_phase_milestone(_event_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSupportPhaseMilestone")
}

/// ```typescript
/// isComponentImpactRule(rule: RegistryV2Rule): boolean
/// ```
pub fn is_component_impact_rule(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComponentImpactRule")
}

/// ```typescript
/// reportLifecycleEvent(event: LifecycleEvent): ReportLifecycleEvent
/// ```
pub fn report_lifecycle_event(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportLifecycleEvent")
}

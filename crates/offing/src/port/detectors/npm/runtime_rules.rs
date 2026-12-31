//! Scaffold for `src/detectors/npm/runtime-rules.ts`.

const SOURCE: &str = "src/detectors/npm/runtime-rules.ts";

/// ```typescript
/// runtimeMajors(value: string, newestRuleMajor: number, hasRule: (major: number) => boolean, scheduledMajors: number[] = []): number[]
/// ```
pub fn runtime_majors(
    _value_1: &str,
    _newest_rule_major_2: f64,
    _has_rule_3: &serde_json::Value,
    _scheduled_majors_4: Option<&[f64]>,
) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "runtimeMajors")
}

/// ```typescript
/// callback_44_58(_, index)
/// ```
pub fn runtime_majors_callback_44_58(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_58")
}

/// ```typescript
/// callback_45_35(major)
/// ```
pub fn runtime_majors_callback_45_35(
    _major_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_35")
}

/// ```typescript
/// callback_49_7(major)
/// ```
pub fn runtime_majors_callback_49_7(
    _major_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_7")
}

/// ```typescript
/// ruleForMajor<Rule extends NodeRuntimeRule>(rules: readonly Rule[], major: number): Rule | undefined
/// ```
pub fn rule_for_major(
    _rules_1: &[serde_json::Value],
    _major_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForMajor")
}

/// ```typescript
/// callback_59_21(rule)
/// ```
pub fn rule_for_major_callback_59_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_21")
}

/// ```typescript
/// runtimeRuleContext<Rule extends NodeRuntimeRule>(nodeRules: readonly Rule[]): RuntimeRuleContext<Rule>
/// ```
pub fn runtime_rule_context(
    _node_rules_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeRuleContext")
}

/// ```typescript
/// callback_63_39(rule)
/// ```
pub fn runtime_rule_context_callback_63_39(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_39")
}

/// ```typescript
/// callback_64_45(rule)
/// ```
pub fn runtime_rule_context_callback_64_45(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_45")
}

/// ```typescript
/// callback_65_57(rule)
/// ```
pub fn runtime_rule_context_callback_65_57(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_57")
}

/// ```typescript
/// matchingRuntimeRules<Rule extends NodeRuntimeRule>(value: string, rules: readonly Rule[], { endedRules, scheduledMajors, newestRuleMajor }: RuntimeRuleContext<Rule>, includeScheduled = true): Array<{ rule: Rule; major: number }>
/// ```
pub fn matching_runtime_rules(
    _value_1: &str,
    _rules_2: &[serde_json::Value],
    _binding_3: &serde_json::Value,
    _include_scheduled_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matchingRuntimeRules")
}

/// ```typescript
/// callback_79_5(major)
/// ```
pub fn matching_runtime_rules_callback_79_5(
    _major_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_5")
}

/// ```typescript
/// callback_82_25(major)
/// ```
pub fn matching_runtime_rules_callback_82_25(
    _major_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_25")
}

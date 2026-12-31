//! Scaffold for `src/fleet-policy/merge.ts`.

const SOURCE: &str = "src/fleet-policy/merge.ts";

/// ```typescript
/// new(message: string, readonly reason: "expired-exception" | "unauthorized-override")
/// ```
pub fn fleet_policy_error_new(
    _message_1: &str,
    _reason_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// formatSource(source: PolicySource): string
/// ```
pub fn format_source(_source_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatSource")
}

/// ```typescript
/// tightens(before: PolicyRule, after: PolicyRule, key: RuleKey): boolean
/// ```
pub fn tightens(
    _before_1: &crate::types::PolicyRule,
    _after_2: &crate::types::PolicyRule,
    _key_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "tightens")
}

/// ```typescript
/// mergeRule(previous: EffectiveRule | undefined, rule: PolicyRule, layer: PolicyLayer, index: number, allowed: ReadonlySet<RelaxationKey>): EffectiveRule
/// ```
pub fn merge_rule(
    _previous_1: Option<&serde_json::Value>,
    _rule_2: &crate::types::PolicyRule,
    _layer_3: &serde_json::Value,
    _index_4: f64,
    _allowed_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeRule")
}

/// ```typescript
/// checkedException(exception: PolicyException, layer: PolicyLayer, index: number, organization: PolicyLayer, today: string, allowed: ReadonlySet<RelaxationKey>): EffectivePolicy["exceptions"][number]
/// ```
pub fn checked_exception(
    _exception_1: &crate::types::PolicyException,
    _layer_2: &serde_json::Value,
    _index_3: f64,
    _organization_4: &serde_json::Value,
    _today_5: &str,
    _allowed_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedException")
}

/// ```typescript
/// mergeFleetPolicy(organization: PolicyLayer, lowerLayers: readonly PolicyLayer[], allowLoosen: readonly RelaxationKey[], today: string): EffectivePolicy
/// ```
pub fn merge_fleet_policy(
    _organization_1: &serde_json::Value,
    _lower_layers_2: &[serde_json::Value],
    _allow_loosen_3: &[serde_json::Value],
    _today_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeFleetPolicy")
}

/// ```typescript
/// callback_142_25(rule, index)
/// ```
pub fn merge_fleet_policy_callback_142_25(
    _rule_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_25")
}

/// ```typescript
/// callback_150_31(exception, index)
/// ```
pub fn merge_fleet_policy_callback_150_31(
    _exception_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_31")
}

/// ```typescript
/// callback_157_38({ rule })
/// ```
pub fn merge_fleet_policy_callback_157_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_38")
}

/// ```typescript
/// callback_158_34({ exception })
/// ```
pub fn merge_fleet_policy_callback_158_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_34")
}

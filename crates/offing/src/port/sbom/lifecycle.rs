//! Scaffold for `src/sbom/lifecycle.ts`.

const SOURCE: &str = "src/sbom/lifecycle.ts";

/// ```typescript
/// lifecycleRules(data?: ActiveData): Promise<RegistryV2Rule[]>
/// ```
pub fn lifecycle_rules(
    _data_1: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lifecycleRules")
}

/// ```typescript
/// callback_10_28(ecosystem)
/// ```
pub fn lifecycle_rules_callback_10_28(
    _ecosystem_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_28")
}

/// ```typescript
/// callback_12_29(registry)
/// ```
pub fn lifecycle_rules_callback_12_29(
    _registry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_29")
}

/// ```typescript
/// lifecyclePackageRules(rules: readonly RegistryV2Rule[]): RegistryV2Rule[]
/// ```
pub fn lifecycle_package_rules(
    _rules_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lifecyclePackageRules")
}

/// ```typescript
/// callback_16_23(rule)
/// ```
pub fn lifecycle_package_rules_callback_16_23(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_23")
}

/// ```typescript
/// callback_16_51({ kind })
/// ```
pub fn lifecycle_package_rules_callback_16_23_callback_16_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_51")
}

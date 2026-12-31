//! Scaffold for `src/what-if/target.ts`.

const SOURCE: &str = "src/what-if/target.ts";

/// ```typescript
/// simulationTargets(values: readonly string[]): UpgradeTarget[]
/// ```
pub fn simulation_targets(_values_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "simulationTargets")
}

/// ```typescript
/// callback_21_21(value)
/// ```
pub fn simulation_targets_callback_21_21(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_21")
}

/// ```typescript
/// bounds(version: string): [string, string]
/// ```
pub fn bounds(_version_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bounds")
}

/// ```typescript
/// excludesVersion(vers: string, target: string): boolean
/// ```
pub fn excludes_version(_vers_1: &str, _target_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "excludesVersion")
}

/// ```typescript
/// callback_45_36({ comparator, version })
/// ```
pub fn excludes_version_callback_45_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_36")
}

/// ```typescript
/// coversVersion(vers: string, version: string): boolean
/// ```
pub fn covers_version(_vers_1: &str, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversVersion")
}

/// ```typescript
/// callback_73_33(constraint)
/// ```
pub fn covers_version_callback_73_33(
    _constraint_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_33")
}

/// ```typescript
/// lookupTarget(target: UpgradeTarget): Promise<LookupFinding | undefined>
/// ```
pub fn lookup_target(
    _target_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lookupTarget")
}

/// ```typescript
/// targetSupport(target: UpgradeTarget, today: string, rules: readonly RegistryV2Rule[])
/// ```
pub fn target_support(
    _target_1: &serde_json::Value,
    _today_2: &str,
    _rules_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetSupport")
}

//! Scaffold for `src/renovate-preset.ts`.

const SOURCE: &str = "src/renovate-preset.ts";

/// ```typescript
/// isRenovatePackageName(value: string): boolean
/// ```
pub fn is_renovate_package_name(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRenovatePackageName")
}

/// ```typescript
/// renovatePackageName(purl: string): string | undefined
/// ```
pub fn renovate_package_name(_purl_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "renovatePackageName")
}

/// ```typescript
/// datasourceFor(purl: string): string | undefined
/// ```
pub fn datasource_for(_purl_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "datasourceFor")
}

/// ```typescript
/// nodeFloor(replacement: string): string | undefined
/// ```
pub fn node_floor(_replacement_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nodeFloor")
}

/// ```typescript
/// pythonFloorFromMaximum(maximumVersion: unknown): string | undefined
/// ```
pub fn python_floor_from_maximum(
    _maximum_version_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pythonFloorFromMaximum")
}

/// ```typescript
/// callback_82_18(part)
/// ```
pub fn python_floor_from_maximum_callback_82_18(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_18")
}

/// ```typescript
/// compareVersionFloors(left: string, right: string): number
/// ```
pub fn compare_version_floors(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareVersionFloors")
}

/// ```typescript
/// parse(value: string): number[]
/// ```
pub fn compare_version_floors_parse(_value_1: &str) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// callback_95_12(part)
/// ```
pub fn compare_version_floors_parse_callback_95_12(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_12")
}

/// ```typescript
/// ruleKey(rule: RenovatePackageRule): string
/// ```
pub fn rule_key(_rule_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ruleKey")
}

/// ```typescript
/// keepHigherFloor(runtimes: Map<string, RenovatePackageRule>, key: string, allowedVersions: string, pin: RenovatePackageRule): void
/// ```
pub fn keep_higher_floor(
    _runtimes_1: &serde_json::Value,
    _key_2: &str,
    _allowed_versions_3: &str,
    _pin_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "keepHigherFloor")
}

/// ```typescript
/// addNodeRuntime(runtimes: Map<string, RenovatePackageRule>, finding: Finding, replacement: string | undefined)
/// ```
pub fn add_node_runtime(
    _runtimes_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _replacement_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "addNodeRuntime")
}

/// ```typescript
/// addPythonRuntime(runtimes: Map<string, RenovatePackageRule>, finding: Finding, rule: RegistryV2Rule)
/// ```
pub fn add_python_runtime(
    _runtimes_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "addPythonRuntime")
}

/// ```typescript
/// addPackageReplacement(replacements: Map<string, RenovatePackageRule>, finding: Finding, rule: RegistryV2Rule, replacement: string | undefined): void
/// ```
pub fn add_package_replacement(
    _replacements_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _rule_3: &serde_json::Value,
    _replacement_4: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addPackageReplacement")
}

/// ```typescript
/// buildRenovatePreset(findings: readonly Finding[], rules: readonly RegistryV2Rule[]): RenovatePreset
/// ```
pub fn build_renovate_preset(
    _findings_1: &[crate::types::Finding],
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildRenovatePreset")
}

/// ```typescript
/// callback_173_34(rule)
/// ```
pub fn build_renovate_preset_callback_173_34(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_34")
}

/// ```typescript
/// callback_190_78(left, right)
/// ```
pub fn build_renovate_preset_callback_190_78(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_78")
}

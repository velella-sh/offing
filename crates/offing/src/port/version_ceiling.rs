//! Scaffold for `src/version-ceiling.ts`.

const SOURCE: &str = "src/version-ceiling.ts";

/// ```typescript
/// compareVersions(left: Version, right: Version): number
/// ```
pub fn compare_versions(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareVersions")
}

/// ```typescript
/// version(parts: readonly number[]): Version
/// ```
pub fn version(_parts_1: &[f64]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "version")
}

/// ```typescript
/// bump(parts: readonly number[], index: number): Upper
/// ```
pub fn bump(_parts_1: &[f64], _index_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bump")
}

/// ```typescript
/// clauseUpper(clause: string): Upper | null | undefined
/// ```
pub fn clause_upper(_clause_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "clauseUpper")
}

/// ```typescript
/// callback_38_34(part)
/// ```
pub fn clause_upper_callback_38_34(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_34")
}

/// ```typescript
/// groupUpper(group: string): Upper | undefined
/// ```
pub fn group_upper(_group_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "groupUpper")
}

/// ```typescript
/// lineOf(rule: RegistryV2Rule): Version | undefined
/// ```
pub fn line_of(_rule_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// ceilingRule(rules: readonly RegistryV2Rule[], constraint: string, segment: number, step = 1): RegistryV2Rule | undefined
/// ```
pub fn ceiling_rule(
    _rules_1: &[serde_json::Value],
    _constraint_2: &str,
    _segment_3: f64,
    _step_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ceilingRule")
}

/// ```typescript
/// callback_86_10(rule)
/// ```
pub fn ceiling_rule_callback_86_10(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_10")
}

/// ```typescript
/// callback_87_13(entry): entry is { rule: RegistryV2Rule; line: Version }
/// ```
pub fn ceiling_rule_callback_87_13(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_87_13")
}

/// ```typescript
/// callback_88_11(left, right)
/// ```
pub fn ceiling_rule_callback_88_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_11")
}

/// ```typescript
/// callback_90_30(upper)
/// ```
pub fn ceiling_rule_callback_90_30(
    _upper_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_30")
}

/// ```typescript
/// callback_92_57(part, index)
/// ```
pub fn ceiling_rule_callback_92_57(
    _part_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_57")
}

/// ```typescript
/// permits(line: Version): boolean
/// ```
pub fn ceiling_rule_permits(_line_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "permits")
}

/// ```typescript
/// callback_94_17(upper)
/// ```
pub fn ceiling_rule_permits_callback_94_17(
    _upper_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_17")
}

/// ```typescript
/// callback_99_51(entry)
/// ```
pub fn ceiling_rule_callback_99_51(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_51")
}

/// ```typescript
/// containingRule(rules: readonly RegistryV2Rule[], exact: string): RegistryV2Rule | undefined
/// ```
pub fn containing_rule(
    _rules_1: &[serde_json::Value],
    _exact_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "containingRule")
}

/// ```typescript
/// callback_104_21(rule)
/// ```
pub fn containing_rule_callback_104_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_21")
}

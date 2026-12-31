//! Scaffold for `src/upgrade-completeness/scope.ts`.

const SOURCE: &str = "src/upgrade-completeness/scope.ts";

/// ```typescript
/// scopeKey(occurrence: Pick<UpgradeOccurrence, "ecosystem" | "identity" | "workspace">): string
/// ```
pub fn scope_key(_occurrence_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scopeKey")
}

/// ```typescript
/// evidenceRef(occurrence: UpgradeOccurrence): string
/// ```
pub fn evidence_ref(_occurrence_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "evidenceRef")
}

/// ```typescript
/// comparableRef(occurrence: UpgradeOccurrence | undefined, basis: UpgradeGroup["basis"]): string | undefined
/// ```
pub fn comparable_ref(
    _occurrence_1: Option<&serde_json::Value>,
    _basis_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "comparableRef")
}

/// ```typescript
/// scopeDecision(group: UpgradeGroup, base: UpgradeOccurrence | undefined, head: UpgradeOccurrence, ambiguous: boolean): ScopeDecision
/// ```
pub fn scope_decision(
    _group_1: &serde_json::Value,
    _base_2: Option<&serde_json::Value>,
    _head_3: &serde_json::Value,
    _ambiguous_4: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scopeDecision")
}

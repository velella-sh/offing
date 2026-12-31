//! Scaffold for `src/upgrade-completeness/review.ts`.

const SOURCE: &str = "src/upgrade-completeness/review.ts";

/// ```typescript
/// order(left: string, right: string): number
/// ```
pub fn order(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "order")
}

/// ```typescript
/// slots(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]>
/// ```
pub fn slots(_input_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "slots")
}

/// ```typescript
/// matches(before: readonly UpgradeOccurrence[], after: readonly UpgradeOccurrence[]): Match[]
/// ```
pub fn matches(
    _before_1: &[serde_json::Value],
    _after_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// callback_44_43([key, heads])
/// ```
pub fn matches_callback_44_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_43")
}

/// ```typescript
/// callback_47_22(head)
/// ```
pub fn matches_callback_44_43_callback_47_22(
    _head_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_22")
}

/// ```typescript
/// callback_50_5(left, right)
/// ```
pub fn matches_callback_50_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_5")
}

/// ```typescript
/// transition({ head, base }: Match): UpgradeGroup | undefined
/// ```
pub fn transition(_binding_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "transition")
}

/// ```typescript
/// groupEvidence(group: UpgradeGroup, candidates: readonly Match[]): ReviewedUpgrade
/// ```
pub fn group_evidence(
    _group_1: &serde_json::Value,
    _candidates_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupEvidence")
}

/// ```typescript
/// reviewUpgrades(before: readonly UpgradeOccurrence[], after: readonly UpgradeOccurrence[])
/// ```
pub fn review_upgrades(
    _before_1: &[serde_json::Value],
    _after_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewUpgrades")
}

/// ```typescript
/// callback_89_50([left], [right])
/// ```
pub fn review_upgrades_callback_89_50(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_50")
}

/// ```typescript
/// callback_95_51([left], [right])
/// ```
pub fn review_upgrades_callback_95_51(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_51")
}

/// ```typescript
/// unmatchedEvidence(before: readonly UpgradeOccurrence[], after: readonly UpgradeOccurrence[], groups: readonly ReviewedUpgrade[]): UpgradeEvidence[]
/// ```
pub fn unmatched_evidence(
    _before_1: &[serde_json::Value],
    _after_2: &[serde_json::Value],
    _groups_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "unmatchedEvidence")
}

/// ```typescript
/// callback_107_42(group)
/// ```
pub fn unmatched_evidence_callback_107_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_42")
}

/// ```typescript
/// callback_107_72({ head })
/// ```
pub fn unmatched_evidence_callback_107_42_callback_107_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_72")
}

/// ```typescript
/// callback_109_16({ location, ...entry })
/// ```
pub fn unmatched_evidence_callback_109_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_16")
}

/// ```typescript
/// callback_111_41({ head, base, ambiguous })
/// ```
pub fn unmatched_evidence_callback_111_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_41")
}

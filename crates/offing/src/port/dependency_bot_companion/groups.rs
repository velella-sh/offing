//! Scaffold for `src/dependency-bot-companion/groups.ts`.

const SOURCE: &str = "src/dependency-bot-companion/groups.ts";

/// ```typescript
/// transitionKey(group: UpgradeGroup): string
/// ```
pub fn transition_key(_group_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "transitionKey")
}

/// ```typescript
/// unique<T>(values: readonly T[], compare?: (a: T, b: T) => number): T[]
/// ```
pub fn unique(
    _values_1: &[serde_json::Value],
    _compare_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "unique")
}

/// ```typescript
/// companionGroups(upgrades: readonly ReviewedUpgrade[], proposals: readonly RelatedProposal[] = [], exceptions: readonly UpgradeEvidence["head"][] = []): CompanionGroup[]
/// ```
pub fn companion_groups(
    _upgrades_1: &[serde_json::Value],
    _proposals_2: Option<&[serde_json::Value]>,
    _exceptions_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "companionGroups")
}

/// ```typescript
/// callback_31_23(upgrade)
/// ```
pub fn companion_groups_callback_31_23(
    _upgrade_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_23")
}

/// ```typescript
/// callback_32_47({ head })
/// ```
pub fn companion_groups_callback_31_23_callback_32_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_47")
}

/// ```typescript
/// callback_36_9(proposal)
/// ```
pub fn companion_groups_callback_31_23_callback_36_9(
    _proposal_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_9")
}

/// ```typescript
/// callback_40_31(path)
/// ```
pub fn companion_groups_callback_31_23_callback_36_9_callback_40_31(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_31")
}

/// ```typescript
/// callback_42_12({ number })
/// ```
pub fn companion_groups_callback_31_23_callback_42_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_12")
}

/// ```typescript
/// callback_44_15(entry)
/// ```
pub fn companion_groups_callback_31_23_callback_44_15(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_15")
}

/// ```typescript
/// callback_45_12({ location, exception })
/// ```
pub fn companion_groups_callback_31_23_callback_45_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_12")
}

/// ```typescript
/// callback_46_55(a, b)
/// ```
pub fn companion_groups_callback_31_23_callback_46_55(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_55")
}

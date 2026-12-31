//! Scaffold for `src/fix/codemods/shared/plan.ts`.

const SOURCE: &str = "src/fix/codemods/shared/plan.ts";

/// ```typescript
/// groupByPath<T extends { usage: SourceUsage }>(targets: readonly T[]): Map<string, T[]>
/// ```
pub fn group_by_path(_targets_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupByPath")
}

/// ```typescript
/// sortTargets<T extends { usage: SourceUsage }>(targets: readonly T[], ruleId: (target: T) => string): T[]
/// ```
pub fn sort_targets(
    _targets_1: &[serde_json::Value],
    _rule_id_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortTargets")
}

/// ```typescript
/// callback_21_5(left, right)
/// ```
pub fn sort_targets_callback_21_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_5")
}

/// ```typescript
/// declineAll(targets: readonly { finding: Finding }[], refuse: Refuse | undefined, reason: string): void
/// ```
pub fn decline_all(
    _targets_1: &[serde_json::Value],
    _refuse_2: Option<&serde_json::Value>,
    _reason_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "declineAll")
}

/// ```typescript
/// planEachFile<T>(groups: ReadonlyMap<string, readonly T[]>, plan: (path: string, targets: readonly T[]) => Promise<FilePatch | undefined>): Promise<FilePatch[]>
/// ```
pub fn plan_each_file(
    _groups_1: &serde_json::Value,
    _plan_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planEachFile")
}

/// ```typescript
/// callback_39_46(left, right)
/// ```
pub fn plan_each_file_callback_39_46(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_46")
}

//! Scaffold for `src/actions-lockfile/compare.ts`.

const SOURCE: &str = "src/actions-lockfile/compare.ts";

/// ```typescript
/// key(entry: UpgradeOccurrence): string
/// ```
pub fn key(_entry_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "key")
}

/// ```typescript
/// actionSlots(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]>
/// ```
pub fn action_slots(_input_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionSlots")
}

/// ```typescript
/// compareActionLocks(base: readonly UpgradeOccurrence[], head: readonly UpgradeOccurrence[], locks: { base: ActionsLockfile["status"]; head: ActionsLockfile["status"] }): LockChange[]
/// ```
pub fn compare_action_locks(
    _base_1: &[serde_json::Value],
    _head_2: &[serde_json::Value],
    _locks_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "compareActionLocks")
}

/// ```typescript
/// callback_33_37(status)
/// ```
pub fn compare_action_locks_callback_33_37(
    _status_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_37")
}

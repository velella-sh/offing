//! Scaffold for `src/actions-lockfile/resolve.ts`.

const SOURCE: &str = "src/actions-lockfile/resolve.ts";

/// ```typescript
/// resolveActionLock(occurrence: UpgradeOccurrence, lock: ActionsLockfile): UpgradeOccurrence
/// ```
pub fn resolve_action_lock(
    _occurrence_1: &serde_json::Value,
    _lock_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveActionLock")
}

/// ```typescript
/// callback_13_17(part)
/// ```
pub fn resolve_action_lock_callback_13_17(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_17")
}

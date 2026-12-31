//! Scaffold for `src/actions-lockfile/scan-adapter.ts`.

const SOURCE: &str = "src/actions-lockfile/scan-adapter.ts";

/// ```typescript
/// pinFact(entry: UpgradeOccurrence)
/// ```
pub fn pin_fact(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pinFact")
}

/// ```typescript
/// changeFact({ kind, workflow, pin, base, head }: LockChange)
/// ```
pub fn change_fact(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "changeFact")
}

/// ```typescript
/// commitOf(root: string, ref: string)
/// ```
pub fn commit_of(_root_1: &str, _ts_ref_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commitOf")
}

/// ```typescript
/// scanActionLocks(root: string, refs?: { base: string; head: string })
/// ```
pub fn scan_action_locks(
    _root_1: &str,
    _refs_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanActionLocks")
}

/// ```typescript
/// callback_49_15({ base, head, lockfile })
/// ```
pub fn scan_action_locks_callback_49_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_15")
}

/// ```typescript
/// renderActionLocks(report: Awaited<ReturnType<typeof scanActionLocks>>): string
/// ```
pub fn render_action_locks(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderActionLocks")
}

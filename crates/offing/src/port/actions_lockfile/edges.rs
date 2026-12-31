//! Scaffold for `src/actions-lockfile/edges.ts`.

const SOURCE: &str = "src/actions-lockfile/edges.ts";

/// ```typescript
/// pinRoots(occurrences: readonly UpgradeOccurrence[]): Map<string, Set<string>>
/// ```
pub fn pin_roots(_occurrences_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pinRoots")
}

/// ```typescript
/// occurrenceFor(workflow: string, key: string, parents: readonly string[], commit: string, line: number): UpgradeOccurrence
/// ```
pub fn occurrence_for(
    _workflow_1: &str,
    _key_2: &str,
    _parents_3: &[String],
    _commit_4: &str,
    _line_5: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "occurrenceFor")
}

/// ```typescript
/// indirectLockOccurrences(lock: ActionsLockfile, direct: readonly UpgradeOccurrence[]): UpgradeOccurrence[]
/// ```
pub fn indirect_lock_occurrences(
    _lock_1: &serde_json::Value,
    _direct_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "indirectLockOccurrences")
}

/// ```typescript
/// callback_52_41(key)
/// ```
pub fn indirect_lock_occurrences_callback_52_41(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_41")
}

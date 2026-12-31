//! Scaffold for `src/detectors/npm/lockfiles/shared.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/shared.ts";

/// ```typescript
/// addResolved(target: ResolvedVersions, name: string, version: unknown): void
/// ```
pub fn add_resolved(
    _target_1: &serde_json::Value,
    _name_2: &str,
    _version_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addResolved")
}

/// ```typescript
/// addEdges(graph: DependencyGraph, from: string, ...sections: Array<Record<string, unknown> | undefined>): void
/// ```
pub fn add_edges(
    _graph_1: &serde_json::Value,
    _from_2: &str,
    _sections_3: &[Option<serde_json::Value>],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addEdges")
}

/// ```typescript
/// emptyLockData(): LockData
/// ```
pub fn empty_lock_data() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyLockData")
}

/// ```typescript
/// mergeLockData(root: LockData, own: LockData): { resolved: ResolvedVersions; graph: DependencyGraph }
/// ```
pub fn merge_lock_data(
    _root_1: &serde_json::Value,
    _own_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeLockData")
}

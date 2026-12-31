//! Scaffold for `src/ci-gate/snapshot.ts`.

const SOURCE: &str = "src/ci-gate/snapshot.ts";

/// ```typescript
/// ciSnapshotRepository(root: string, directory: string): Promise<string>
/// ```
pub fn ci_snapshot_repository(_root_1: &str, _directory_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ciSnapshotRepository")
}

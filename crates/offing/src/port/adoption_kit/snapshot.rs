//! Scaffold for `src/adoption-kit/snapshot.ts`.

const SOURCE: &str = "src/adoption-kit/snapshot.ts";

/// ```typescript
/// callback_23_18(file)
/// ```
pub fn callback_23_18(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_18")
}

/// ```typescript
/// includes(file: string)
/// ```
pub fn includes(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// snapshotHead(root: string): string
/// ```
pub fn snapshot_head(_root_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "snapshotHead")
}

/// ```typescript
/// withLocalSnapshot<T>(root: string, base: string, use: (directory: string) => Promise<T>): Promise<T>
/// ```
pub fn with_local_snapshot(
    _root_1: &str,
    _base_2: &str,
    _ts_use_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withLocalSnapshot")
}

/// ```typescript
/// withRemoteSnapshot<T>(host: FleetHost, repository: FleetRepository, base: string, use: (directory: string) => Promise<T>): Promise<T>
/// ```
pub fn with_remote_snapshot(
    _host_1: &serde_json::Value,
    _repository_2: &serde_json::Value,
    _base_3: &str,
    _ts_use_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withRemoteSnapshot")
}

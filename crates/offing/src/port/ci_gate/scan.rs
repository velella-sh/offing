//! Scaffold for `src/ci-gate/scan.ts`.

const SOURCE: &str = "src/ci-gate/scan.ts";

/// ```typescript
/// repositoryFile(root: string, path: string): Promise<string>
/// ```
pub fn repository_file(_root_1: &str, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryFile")
}

/// ```typescript
/// digestOf(inputs: readonly unknown[]): string
/// ```
pub fn digest_of(_inputs_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digestOf")
}

/// ```typescript
/// snapshotConfig(head: string)
/// ```
pub fn snapshot_config(_head_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "snapshotConfig")
}

/// ```typescript
/// callback_45_40(error: NodeJS.ErrnoException)
/// ```
pub fn snapshot_config_callback_45_40(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_40")
}

/// ```typescript
/// snapshotInputs(root: string, head: string, options: ScanOptions)
/// ```
pub fn snapshot_inputs(
    _root_1: &str,
    _head_2: &str,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "snapshotInputs")
}

/// ```typescript
/// callback_63_39(path)
/// ```
pub fn snapshot_inputs_callback_63_39(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_39")
}

/// ```typescript
/// exportHead(repository: string, range: Extract<Range, { kind: "range" | "full" }>, directory: string, options: ScanOptions)
/// ```
pub fn export_head(
    _repository_1: &str,
    _range_2: &serde_json::Value,
    _directory_3: &str,
    _options_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exportHead")
}

/// ```typescript
/// scanCiRange(root: string, range: Extract<Range, { kind: "range" | "full" }>, options: ScanOptions)
/// ```
pub fn scan_ci_range(
    _root_1: &str,
    _range_2: &serde_json::Value,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanCiRange")
}

/// ```typescript
/// scan(snapshot: string)
/// ```
pub fn scan_ci_range_scan(_snapshot_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// scanPair({ directory, repository, head, range, scan, paths }: Pair)
/// ```
pub fn scan_pair(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanPair")
}

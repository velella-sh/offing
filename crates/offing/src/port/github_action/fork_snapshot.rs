//! Scaffold for `src/github-action/fork-snapshot.ts`.

const SOURCE: &str = "src/github-action/fork-snapshot.ts";

/// ```typescript
/// safeForkPath(path: unknown): path is string
/// ```
pub fn safe_fork_path(_path_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "safeForkPath")
}

/// ```typescript
/// callback_28_28(character)
/// ```
pub fn safe_fork_path_callback_28_28(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_28")
}

/// ```typescript
/// callback_31_14(part)
/// ```
pub fn safe_fork_path_callback_31_14(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_14")
}

/// ```typescript
/// filesInTree(root: string, ref: string): GitBlob[]
/// ```
pub fn files_in_tree(_root_1: &str, _ts_ref_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "filesInTree")
}

/// ```typescript
/// copyRegularTree(root: string, ref: string, destination: string): Promise<void>
/// ```
pub fn copy_regular_tree(
    _root_1: &str,
    _ts_ref_2: &str,
    _destination_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "copyRegularTree")
}

/// ```typescript
/// callback_62_43({ object })
/// ```
pub fn copy_regular_tree_callback_62_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_43")
}

/// ```typescript
/// confinedReadOnly(root: string): ScanFileSystem
/// ```
pub fn confined_read_only(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "confinedReadOnly")
}

/// ```typescript
/// inside(path: string)
/// ```
pub fn confined_read_only_inside(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inside")
}

/// ```typescript
/// confined(path: string)
/// ```
pub fn confined_read_only_confined(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "confined")
}

/// ```typescript
/// denyWrite(): Promise<never>
/// ```
pub fn confined_read_only_deny_write() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "denyWrite")
}

/// ```typescript
/// readDirectory(path)
/// ```
pub fn confined_read_only_read_directory(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDirectory")
}

/// ```typescript
/// readBytes(path)
/// ```
pub fn confined_read_only_read_bytes(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBytes")
}

/// ```typescript
/// readText(path)
/// ```
pub fn confined_read_only_read_text(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// size(path)
/// ```
pub fn confined_read_only_size(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "size")
}

/// ```typescript
/// stat(path)
/// ```
pub fn confined_read_only_stat(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stat")
}

/// ```typescript
/// realPath(path)
/// ```
pub fn confined_read_only_real_path(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "realPath")
}

/// ```typescript
/// exists(path)
/// ```
pub fn confined_read_only_exists(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// scanTree(root: string, ref: string): Promise<Finding[]>
/// ```
pub fn scan_tree(_root_1: &str, _ts_ref_2: &str) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "scanTree")
}

/// ```typescript
/// diffForkTrees(root: string, range: string): Promise<DiffResult>
/// ```
pub fn diff_fork_trees(_root_1: &str, _range_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diffForkTrees")
}

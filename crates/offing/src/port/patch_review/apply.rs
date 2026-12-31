//! Scaffold for `src/patch-review/apply.ts`.

const SOURCE: &str = "src/patch-review/apply.ts";

/// ```typescript
/// patchBase(root: string, base: string): string
/// ```
pub fn patch_base(_root_1: &str, _base_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "patchBase")
}

/// ```typescript
/// applySnapshotPatch(directory: string, bytes: Buffer): Map<string, string>
/// ```
pub fn apply_snapshot_patch(
    _directory_1: &str,
    _bytes_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applySnapshotPatch")
}

/// ```typescript
/// run(flags: string[])
/// ```
pub fn apply_snapshot_patch_run(_flags_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// pureRenames(text: string, stats: string): Map<string, string>
/// ```
pub fn pure_renames(_text_1: &str, _stats_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pureRenames")
}

//! Scaffold for `src/plan-touch-set.ts`.

const SOURCE: &str = "src/plan-touch-set.ts";

/// ```typescript
/// repoPath(path: string): string
/// ```
pub fn repo_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repoPath")
}

/// ```typescript
/// basename(path: string): string
/// ```
pub fn basename(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "basename")
}

/// ```typescript
/// directory(path: string): string
/// ```
pub fn directory(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "directory")
}

/// ```typescript
/// joinPosix(dir: string, name: string): string
/// ```
pub fn join_posix(_dir_1: &str, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "joinPosix")
}

/// ```typescript
/// packetAffectedFiles(finding: Finding): string[]
/// ```
pub fn packet_affected_files(_finding_1: &crate::types::Finding) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "packetAffectedFiles")
}

/// ```typescript
/// callback_80_64(usage)
/// ```
pub fn packet_affected_files_callback_80_64(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_64")
}

/// ```typescript
/// lockNamesForManifest(name: string): readonly string[] | undefined
/// ```
pub fn lock_names_for_manifest(_name_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "lockNamesForManifest")
}

/// ```typescript
/// lockfilesForManifest(manifestPath: string, present: ReadonlySet<string>): string[]
/// ```
pub fn lockfiles_for_manifest(
    _manifest_path_1: &str,
    _present_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "lockfilesForManifest")
}

/// ```typescript
/// callback_99_33(name)
/// ```
pub fn lockfiles_for_manifest_callback_99_33(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_33")
}

/// ```typescript
/// callback_99_72(candidate)
/// ```
pub fn lockfiles_for_manifest_callback_99_72(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_72")
}

/// ```typescript
/// manifestsForLockfile(lockPath: string, present: ReadonlySet<string>): string[]
/// ```
pub fn manifests_for_lockfile(
    _lock_path_1: &str,
    _present_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "manifestsForLockfile")
}

/// ```typescript
/// callback_110_28(name)
/// ```
pub fn manifests_for_lockfile_callback_110_28(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_28")
}

/// ```typescript
/// callback_110_67(candidate)
/// ```
pub fn manifests_for_lockfile_callback_110_67(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_67")
}

/// ```typescript
/// touchSet(finding: Finding, context: TouchSetContext): string[]
/// ```
pub fn touch_set(
    _finding_1: &crate::types::Finding,
    _context_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "touchSet")
}

/// ```typescript
/// callback_121_45(path)
/// ```
pub fn touch_set_callback_121_45(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_45")
}

/// ```typescript
/// callback_141_26(left, right)
/// ```
pub fn touch_set_callback_141_26(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_26")
}

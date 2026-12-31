//! Scaffold for `src/detectors/python/parse-lockfiles.ts`.

const SOURCE: &str = "src/detectors/python/parse-lockfiles.ts";

/// ```typescript
/// collectTomlLock(contents: string, target: ResolvedVersions): void
/// ```
pub fn collect_toml_lock(
    _contents_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectTomlLock")
}

/// ```typescript
/// collectPipfileLock(contents: string, target: ResolvedVersions): void
/// ```
pub fn collect_pipfile_lock(
    _contents_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPipfileLock")
}

/// ```typescript
/// collectLockfiles(root: string, target: ResolvedVersions): Promise<void>
/// ```
pub fn collect_lockfiles(_root_1: &str, _target_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectLockfiles")
}

/// ```typescript
/// callback_36_64(name)
/// ```
pub fn collect_lockfiles_callback_36_64(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_64")
}

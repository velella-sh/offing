//! Scaffold for `src/detectors/npm/lockfiles/index.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/index.ts";

/// ```typescript
/// parseLockContents(lockfiles: readonly (string | undefined)[]): LockData
/// ```
pub fn parse_lock_contents(
    _lockfiles_1: &[Option<String>],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseLockContents")
}

/// ```typescript
/// collectLockData(root: string): Promise<LockData>
/// ```
pub fn collect_lock_data(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectLockData")
}

/// ```typescript
/// callback_26_63(name)
/// ```
pub fn collect_lock_data_callback_26_63(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_63")
}

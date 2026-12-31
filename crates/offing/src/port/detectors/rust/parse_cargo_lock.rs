//! Scaffold for `src/detectors/rust/parse-cargo-lock.ts`.

const SOURCE: &str = "src/detectors/rust/parse-cargo-lock.ts";

/// ```typescript
/// parseCargoLock(contents: string): CargoLockPackage[]
/// ```
pub fn parse_cargo_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCargoLock")
}

/// ```typescript
/// finish(): void
/// ```
pub fn parse_cargo_lock_finish() -> crate::StubResult<()> {
    crate::stub(SOURCE, "finish")
}

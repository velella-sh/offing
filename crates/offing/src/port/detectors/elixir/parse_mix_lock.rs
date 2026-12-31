//! Scaffold for `src/detectors/elixir/parse-mix-lock.ts`.

const SOURCE: &str = "src/detectors/elixir/parse-mix-lock.ts";

/// ```typescript
/// parseMixLock(contents: string): MixLockPackageDeclaration[]
/// ```
pub fn parse_mix_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseMixLock")
}

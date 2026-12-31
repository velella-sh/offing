//! Scaffold for `src/detectors/npm/lockfiles/pnpm-lock.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/pnpm-lock.ts";

/// ```typescript
/// packageFromPnpmKey(rawKey: string): { name: string; version: string } | undefined
/// ```
pub fn package_from_pnpm_key(_raw_key_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageFromPnpmKey")
}

/// ```typescript
/// parsePnpmLock(contents: string, { versions: target, graph }: LockData): void
/// ```
pub fn parse_pnpm_lock(_contents_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parsePnpmLock")
}

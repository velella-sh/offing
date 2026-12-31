//! Scaffold for `src/detectors/npm/lockfiles/bun-lock.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/bun-lock.ts";

/// ```typescript
/// packageFromBunDescriptor(rawKey: string): { name: string; version: string } | undefined
/// ```
pub fn package_from_bun_descriptor(
    _raw_key_1: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageFromBunDescriptor")
}

/// ```typescript
/// parseBunLock(contents: string, { versions: target, graph }: LockData): void
/// ```
pub fn parse_bun_lock(_contents_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parseBunLock")
}

/// ```typescript
/// callback_47_9(item): item is Record<string, unknown>
/// ```
pub fn parse_bun_lock_callback_47_9(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_47_9")
}

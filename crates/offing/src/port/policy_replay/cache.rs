//! Scaffold for `src/policy-replay/cache.ts`.

const SOURCE: &str = "src/policy-replay/cache.ts";

/// ```typescript
/// replayScanKey(revisions: ReplayRevisions, provenance: ReplayProvenance): string
/// ```
pub fn replay_scan_key(
    _revisions_1: &serde_json::Value,
    _provenance_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "replayScanKey")
}

/// ```typescript
/// diskReplayCache<Scan>(directory: string, valid: (value: unknown) => value is Scan): ReplayScanCache<Scan>
/// ```
pub fn disk_replay_cache(
    _directory_1: &str,
    _valid_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diskReplayCache")
}

/// ```typescript
/// file(key: string)
/// ```
pub fn disk_replay_cache_file(_key_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// get(key)
/// ```
pub fn disk_replay_cache_get(_key_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "get")
}

/// ```typescript
/// set(key, value)
/// ```
pub fn disk_replay_cache_set(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "set")
}

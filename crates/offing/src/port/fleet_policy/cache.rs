//! Scaffold for `src/fleet-policy/cache.ts`.

const SOURCE: &str = "src/fleet-policy/cache.ts";

/// ```typescript
/// digest(value: string): string
/// ```
pub fn digest(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// entryKey(reference: PolicyReference, commit: string): string
/// ```
pub fn entry_key(_reference_1: &serde_json::Value, _commit_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "entryKey")
}

/// ```typescript
/// aliasPath(root: string, reference: PolicyReference): string
/// ```
pub fn alias_path(_root_1: &str, _reference_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "aliasPath")
}

/// ```typescript
/// writeCacheFile(path: string, text: string): Promise<void>
/// ```
pub fn write_cache_file(_path_1: &str, _text_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeCacheFile")
}

/// ```typescript
/// cachedPolicy(reference: PolicyReference, root = join(defaultCacheDirectory(), "fleet-policy")): Promise<RemotePolicySnapshot | undefined>
/// ```
pub fn cached_policy(
    _reference_1: &serde_json::Value,
    _root_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "cachedPolicy")
}

/// ```typescript
/// savePolicy(reference: PolicyReference, snapshot: RemotePolicySnapshot, root = join(defaultCacheDirectory(), "fleet-policy")): Promise<void>
/// ```
pub fn save_policy(
    _reference_1: &serde_json::Value,
    _snapshot_2: &serde_json::Value,
    _root_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "savePolicy")
}

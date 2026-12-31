//! Scaffold for `src/fleet/cache.ts`.

const SOURCE: &str = "src/fleet/cache.ts";

/// ```typescript
/// fleetCacheKey(parts: readonly string[]): string
/// ```
pub fn fleet_cache_key(_parts_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fleetCacheKey")
}

/// ```typescript
/// isFinding(value: unknown): value is RollupFinding
/// ```
pub fn is_finding(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFinding")
}

/// ```typescript
/// readFleetCache(cache: string, key: string): Promise<RollupFinding[] | undefined>
/// ```
pub fn read_fleet_cache(
    _cache_1: &str,
    _key_2: &str,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "readFleetCache")
}

/// ```typescript
/// writeFleetCache(cache: string, key: string, findings: readonly RollupFinding[]): Promise<void>
/// ```
pub fn write_fleet_cache(
    _cache_1: &str,
    _key_2: &str,
    _findings_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeFleetCache")
}

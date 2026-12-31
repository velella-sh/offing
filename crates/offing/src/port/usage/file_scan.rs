//! Scaffold for `src/usage/file-scan.ts`.

const SOURCE: &str = "src/usage/file-scan.ts";

/// ```typescript
/// textAt(values: readonly string[], index: number): string
/// ```
pub fn text_at(_values_1: &[String], _index_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "textAt")
}

/// ```typescript
/// mayHoldCall(line: string, filter: CallHitFilter): boolean
/// ```
pub fn may_hold_call(_line_1: &str, _filter_2: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "mayHoldCall")
}

/// ```typescript
/// callback_53_57(needle)
/// ```
pub fn may_hold_call_callback_53_57(
    _needle_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_57")
}

/// ```typescript
/// pushCallHits(scan: FileScan, contractId: string, symbol: string, pattern: RegExp, filter: CallHitFilter): void
/// ```
pub fn push_call_hits(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _symbol_3: &str,
    _pattern_4: &serde_json::Value,
    _filter_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pushCallHits")
}

/// ```typescript
/// cachedPattern(cache: Map<string, RegExp>, key: string, build: () => RegExp): RegExp
/// ```
pub fn cached_pattern(
    _cache_1: &serde_json::Value,
    _key_2: &str,
    _build_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cachedPattern")
}

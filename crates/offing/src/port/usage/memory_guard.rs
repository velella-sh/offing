//! Scaffold for `src/usage/memory-guard.ts`.

const SOURCE: &str = "src/usage/memory-guard.ts";

/// ```typescript
/// new(usedBytes: number, limitBytes: number)
/// ```
pub fn scan_memory_error_new(
    _used_bytes_1: f64,
    _limit_bytes_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// megabytes(bytes: number): number
/// ```
pub fn scan_memory_error_new_megabytes(_bytes_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "megabytes")
}

/// ```typescript
/// openMemoryGuard(statistics: () => { used_heap_size: number; heap_size_limit: number } = getHeapStatistics): () => void
/// ```
pub fn open_memory_guard(
    _statistics_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "openMemoryGuard")
}

/// ```typescript
/// callback_30_10()
/// ```
pub fn open_memory_guard_callback_30_10() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_10")
}

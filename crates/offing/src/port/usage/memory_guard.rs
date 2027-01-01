//! Port of `src/usage/memory-guard.ts`.

use crate::port::required::{CoreResult, JsError};

/// Share of the heap limit a scan may use before it stops.
pub const HEAP_USE_LIMIT: f64 = 0.85;
/// Heap the limit reports but old space cannot use.
pub const RESERVED_BYTES: f64 = 64.0 * 1024.0 * 1024.0;
/// How many files pass between two heap checks.
pub const CHECK_EVERY: u64 = 50;

fn megabytes(bytes: f64) -> f64 {
    (bytes / 1024.0 / 1024.0).round()
}

/// The error raised when a scan would exhaust the heap.
pub fn scan_memory_error_new(used_bytes: f64, limit_bytes: f64) -> CoreResult<JsError> {
    Ok(JsError::new(
        "ScanMemoryError",
        format!(
            "Scan stopped: the heap reached {} MB of its {} MB limit.",
            megabytes(used_bytes),
            megabytes(limit_bytes)
        ),
    )
    .with_code("scan-memory-exceeded"))
}

pub type HeapStatistics = Box<dyn FnMut() -> (f64, f64)>;

/// A native scan has no V8 heap to inspect; the default statistics never trip the guard.
fn default_statistics() -> (f64, f64) {
    (0.0, f64::MAX)
}

pub struct MemoryGuard {
    seen: u64,
    statistics: HeapStatistics,
}

impl MemoryGuard {
    pub fn new(statistics: impl FnMut() -> (f64, f64) + 'static) -> Self {
        Self {
            seen: 0,
            statistics: Box::new(statistics),
        }
    }

    pub fn default_guard() -> Self {
        Self {
            seen: 0,
            statistics: Box::new(default_statistics),
        }
    }

    pub fn check(&mut self) -> CoreResult<()> {
        self.seen += 1;
        if !self.seen.is_multiple_of(CHECK_EVERY) {
            return Ok(());
        }
        let (used, limit) = (self.statistics)();
        let ceiling = (limit * HEAP_USE_LIMIT).min(limit - RESERVED_BYTES);
        if used > ceiling {
            return Err(scan_memory_error_new(used, limit)?);
        }
        Ok(())
    }
}

/// Returns a guard to call once per file; throws `ScanMemoryError` when the heap is nearly full.
pub fn open_memory_guard(statistics: Option<HeapStatistics>) -> MemoryGuard {
    match statistics {
        Some(statistics) => MemoryGuard {
            seen: 0,
            statistics,
        },
        None => MemoryGuard::default_guard(),
    }
}

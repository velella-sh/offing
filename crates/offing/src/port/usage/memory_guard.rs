//! Port of `src/usage/memory-guard.ts`.

use std::time::{Duration, Instant};

use crate::port::required::{CoreResult, JsError};

/// Share of the heap limit a scan may use before it stops.
pub const HEAP_USE_LIMIT: f64 = 0.85;
/// Heap the limit reports but old space cannot use.
pub const RESERVED_BYTES: f64 = 64.0 * 1024.0 * 1024.0;
/// How many files pass between two heap checks.
pub const CHECK_EVERY: u64 = 50;

/// Default budget for a native Rust scan; Node uses V8's heap limit instead.
pub const DEFAULT_NATIVE_LIMIT_BYTES: f64 = 1024.0 * 1024.0 * 1024.0;
const NATIVE_SAMPLE_INTERVAL: Duration = Duration::from_millis(250);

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

fn native_memory_limit() -> f64 {
    std::env::var("OFFING_SCAN_MEMORY_LIMIT_BYTES")
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > RESERVED_BYTES)
        .unwrap_or(DEFAULT_NATIVE_LIMIT_BYTES)
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_status_rss(status: &str) -> Option<f64> {
    status.lines().find_map(|line| {
        let kilobytes = line
            .strip_prefix("VmRSS:")?
            .trim()
            .strip_suffix("kB")?
            .trim()
            .parse::<f64>()
            .ok()?;
        kilobytes.is_finite().then_some(kilobytes * 1024.0)
    })
}

#[cfg(target_os = "linux")]
fn native_used_bytes() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_proc_status_rss(&status)
}

#[cfg(target_os = "macos")]
fn native_used_bytes() -> Option<f64> {
    let pid = std::process::id().to_string();
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let kilobytes = String::from_utf8(output.stdout)
        .ok()?
        .trim()
        .parse::<f64>()
        .ok()?;
    Some(kilobytes * 1024.0)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn native_used_bytes() -> Option<f64> {
    None
}

fn default_statistics() -> impl FnMut() -> (f64, f64) {
    let mut sample: Option<(Instant, (f64, f64))> = None;
    move || {
        let now = Instant::now();
        if let Some((at, value)) = sample
            && now.duration_since(at) < NATIVE_SAMPLE_INTERVAL
        {
            return value;
        }
        let value = (native_used_bytes().unwrap_or(0.0), native_memory_limit());
        sample = Some((now, value));
        value
    }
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
            statistics: Box::new(default_statistics()),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn injected(used_mb: f64, limit_mb: f64) -> MemoryGuard {
        let megabyte = 1024.0 * 1024.0;
        MemoryGuard::new(move || (used_mb * megabyte, limit_mb * megabyte))
    }

    #[test]
    fn the_guard_stays_quiet_while_the_heap_has_room() {
        let mut check = injected(100.0, 1000.0);
        for _ in 0..500 {
            check.check().unwrap();
        }
    }

    #[test]
    fn the_guard_keeps_a_reserve_below_a_small_heap_limit() {
        let mut check = injected(95.0, 144.0);
        let mut failure = None;
        for _ in 0..500 {
            if let Err(error) = check.check() {
                failure = Some(error);
                break;
            }
        }
        let error = failure.expect("small heap limit must trip the reserve guard");
        assert_eq!(error.name, "ScanMemoryError");
        assert_eq!(error.code.as_deref(), Some("scan-memory-exceeded"));
    }

    #[test]
    fn the_guard_stops_with_a_clear_error_when_the_heap_is_nearly_full() {
        let mut check = injected(950.0, 1000.0);
        let mut failure = None;
        for _ in 0..500 {
            if let Err(error) = check.check() {
                failure = Some(error);
                break;
            }
        }
        let error = failure.expect("nearly full heap must trip the guard");
        assert_eq!(error.name, "ScanMemoryError");
        assert_eq!(error.code.as_deref(), Some("scan-memory-exceeded"));
        assert!(
            error.message.contains("heap reached 950 MB of its 1000 MB"),
            "{}",
            error.message
        );
    }

    #[test]
    fn reads_linux_rss_from_status_kilobytes_without_page_size() {
        let status = "Name:\tfixture\nVmRSS:\t   2048 kB\n";
        assert_eq!(parse_proc_status_rss(status), Some(2048.0 * 1024.0));
        assert_eq!(parse_proc_status_rss("Name:\tfixture\n"), None);
        assert_eq!(parse_proc_status_rss("VmRSS:\t NaN kB\n"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_reads_current_process_rss_from_proc_status() {
        let used = native_used_bytes().expect("Linux process status reports VmRSS");
        assert!(used > 0.0, "RSS must be positive, got {used}");
    }

    #[test]
    fn default_guard_uses_a_native_limit() {
        let mut statistics = default_statistics();
        let (used, limit) = statistics();
        assert!(used.is_finite() && used >= 0.0);
        assert_eq!(limit, DEFAULT_NATIVE_LIMIT_BYTES);
        const { assert!(DEFAULT_NATIVE_LIMIT_BYTES > RESERVED_BYTES) };
    }
}

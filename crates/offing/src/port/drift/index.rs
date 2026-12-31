//! Scaffold for `src/drift/index.ts`.

const SOURCE: &str = "src/drift/index.ts";

/// ```typescript
/// compareReleases(a: string, b: string): number
/// ```
pub fn compare_releases(_a_1: &str, _b_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareReleases")
}

/// ```typescript
/// byLocation(a: RuntimePin, b: RuntimePin): number
/// ```
pub fn by_location(_a_1: &serde_json::Value, _b_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "byLocation")
}

/// ```typescript
/// scopeContains(scope: string, directory: string): boolean
/// ```
pub fn scope_contains(_scope_1: &str, _directory_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "scopeContains")
}

/// ```typescript
/// lowestInScope(directory: string | undefined, pins: readonly RuntimePin[]): string | undefined
/// ```
pub fn lowest_in_scope(
    _directory_1: Option<&str>,
    _pins_2: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lowestInScope")
}

/// ```typescript
/// analyzeDrift(root: string, collectors: readonly DriftCollector[] = driftCollectors): Promise<DriftReport>
/// ```
pub fn analyze_drift(
    _root_1: &str,
    _collectors_2: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeDrift")
}

/// ```typescript
/// callback_84_32(pin)
/// ```
pub fn analyze_drift_callback_84_32(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_32")
}

/// ```typescript
/// callback_85_45(pin)
/// ```
pub fn analyze_drift_callback_85_45(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_45")
}

/// ```typescript
/// callback_99_40(release)
/// ```
pub fn analyze_drift_callback_99_40(
    _release_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_40")
}

/// ```typescript
/// callback_106_13(pin)
/// ```
pub fn analyze_drift_callback_106_13(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_13")
}

/// ```typescript
/// callback_119_17(a, b)
/// ```
pub fn analyze_drift_callback_119_17(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_17")
}

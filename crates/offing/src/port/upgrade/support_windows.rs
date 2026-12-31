//! Scaffold for `src/upgrade/support-windows.ts`.

const SOURCE: &str = "src/upgrade/support-windows.ts";

/// ```typescript
/// requireDate(value: string, label: string): void
/// ```
pub fn require_date(_value_1: &str, _label_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "requireDate")
}

/// ```typescript
/// addDays(date: string, days: number): string
/// ```
pub fn add_days(_date_1: &str, _days_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "addDays")
}

/// ```typescript
/// diffDays(from: string, to: string): number
/// ```
pub fn diff_days(_from_1: &str, _to_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "diffDays")
}

/// ```typescript
/// mergeIntervals(intervals: readonly Interval[]): Interval[]
/// ```
pub fn merge_intervals(
    _intervals_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "mergeIntervals")
}

/// ```typescript
/// callback_65_5(left, right)
/// ```
pub fn merge_intervals_callback_65_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_5")
}

/// ```typescript
/// activeInterval(windows: readonly Interval[], asOf: string): Interval | undefined
/// ```
pub fn active_interval(
    _windows_1: &[serde_json::Value],
    _as_of_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "activeInterval")
}

/// ```typescript
/// callback_80_23(window)
/// ```
pub fn active_interval_callback_80_23(
    _window_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_23")
}

/// ```typescript
/// explicitInterval(window: SupportOptimizerWindow, label: string): Interval | undefined
/// ```
pub fn explicit_interval(
    _window_1: &serde_json::Value,
    _label_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "explicitInterval")
}

/// ```typescript
/// reject(query: WindowQuery, version: string, reason: SupportOptimizerUnknownReason, detail: string): undefined
/// ```
pub fn reject(
    _query_1: &serde_json::Value,
    _version_2: &str,
    _reason_3: &serde_json::Value,
    _detail_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reject")
}

/// ```typescript
/// rejectLts(query: WindowQuery, version: string): undefined
/// ```
pub fn reject_lts(_query_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "rejectLts")
}

/// ```typescript
/// suppliedWindows(query: WindowQuery, explicit: Readonly<Record<string, readonly SupportOptimizerWindow[]>>, version: string): Interval[] | undefined
/// ```
pub fn supplied_windows(
    _query_1: &serde_json::Value,
    _explicit_2: &serde_json::Value,
    _version_3: &str,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "suppliedWindows")
}

/// ```typescript
/// callback_129_33(window)
/// ```
pub fn supplied_windows_callback_129_33(
    _window_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_33")
}

/// ```typescript
/// callback_130_34(interval): interval is Interval
/// ```
pub fn supplied_windows_callback_130_34(
    _interval_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_130_34")
}

/// ```typescript
/// lineWindow(query: WindowQuery, line: ReleaseLine, version: string): Interval[] | undefined
/// ```
pub fn line_window(
    _query_1: &serde_json::Value,
    _line_2: &serde_json::Value,
    _version_3: &str,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "lineWindow")
}

/// ```typescript
/// releaseLineCandidate(query: WindowQuery, version: string, listed: boolean): Candidate | undefined
/// ```
pub fn release_line_candidate(
    _query_1: &serde_json::Value,
    _version_2: &str,
    _listed_3: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "releaseLineCandidate")
}

/// ```typescript
/// callback_160_44(entry)
/// ```
pub fn release_line_candidate_callback_160_44(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_44")
}

/// ```typescript
/// callback_161_29(entry)
/// ```
pub fn release_line_candidate_callback_161_29(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_29")
}

/// ```typescript
/// activeCandidate(query: WindowQuery, version: string, windows: readonly Interval[] | undefined, lts: boolean): Candidate | undefined
/// ```
pub fn active_candidate(
    _query_1: &serde_json::Value,
    _version_2: &str,
    _windows_3: Option<&[serde_json::Value]>,
    _lts_4: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "activeCandidate")
}

/// ```typescript
/// callback_181_34(window)
/// ```
pub fn active_candidate_callback_181_34(
    _window_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_181_34")
}

/// ```typescript
/// callback_182_32(window)
/// ```
pub fn active_candidate_callback_182_32(
    _window_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_182_32")
}

/// ```typescript
/// candidateFor(query: WindowQuery, version: string): Candidate | undefined
/// ```
pub fn candidate_for(
    _query_1: &serde_json::Value,
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "candidateFor")
}

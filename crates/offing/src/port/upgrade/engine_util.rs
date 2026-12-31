//! Scaffold for `src/upgrade/engine-util.ts`.

const SOURCE: &str = "src/upgrade/engine-util.ts";

/// ```typescript
/// compareText(left: string, right: string): number
/// ```
pub fn compare_text(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareText")
}

/// ```typescript
/// at<T>(list: readonly T[], index: number): T
/// ```
pub fn at(_list_1: &[serde_json::Value], _index_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "at")
}

/// ```typescript
/// isNonEmptyList(value: unknown): boolean
/// ```
pub fn is_non_empty_list(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNonEmptyList")
}

/// ```typescript
/// rangeMatches(range: VersRange | string, version: string): boolean
/// ```
pub fn range_matches(_range_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rangeMatches")
}

/// ```typescript
/// errorText(error: unknown): string
/// ```
pub fn error_text(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "errorText")
}

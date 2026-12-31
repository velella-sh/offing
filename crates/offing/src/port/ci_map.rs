//! Scaffold for `src/ci-map.ts`.

const SOURCE: &str = "src/ci-map.ts";

/// ```typescript
/// day(date: string): number
/// ```
pub fn day(_date_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "day")
}

/// ```typescript
/// position(date: string, today: string, jobs: readonly JobDeadline[]): number
/// ```
pub fn position(
    _date_1: &str,
    _today_2: &str,
    _jobs_3: &[crate::types::JobDeadline],
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "position")
}

/// ```typescript
/// callback_15_36(job)
/// ```
pub fn position_callback_15_36(_job_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_36")
}

/// ```typescript
/// ciMapText(jobs: readonly JobDeadline[], today: string): string[]
/// ```
pub fn ci_map_text(
    _jobs_1: &[crate::types::JobDeadline],
    _today_2: &str,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ciMapText")
}

/// ```typescript
/// callback_22_26(job)
/// ```
pub fn ci_map_text_callback_22_26(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_26")
}

/// ```typescript
/// callback_23_39(name)
/// ```
pub fn ci_map_text_callback_23_39(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_39")
}

/// ```typescript
/// callback_29_31(job)
/// ```
pub fn ci_map_text_callback_29_31(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_31")
}

/// ```typescript
/// ciMapHtml(jobs: readonly JobDeadline[], today: string, escape: (value: string) => string): string
/// ```
pub fn ci_map_html(
    _jobs_1: &[crate::types::JobDeadline],
    _today_2: &str,
    _escape_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ciMapHtml")
}

/// ```typescript
/// callback_57_35({ state, label, mark })
/// ```
pub fn ci_map_html_callback_57_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_35")
}

/// ```typescript
/// callback_58_31(job)
/// ```
pub fn ci_map_html_callback_57_35_callback_58_31(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_31")
}

/// ```typescript
/// callback_60_28(job)
/// ```
pub fn ci_map_html_callback_57_35_callback_60_28(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_28")
}

//! Scaffold for `src/upgrade/support-report.ts`.

const SOURCE: &str = "src/upgrade/support-report.ts";

/// ```typescript
/// distinct<T>(entries: readonly T[], fields: (entry: T) => readonly string[]): T[]
/// ```
pub fn distinct(
    _entries_1: &[serde_json::Value],
    _fields_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "distinct")
}

/// ```typescript
/// callback_20_37(entry)
/// ```
pub fn distinct_callback_20_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_37")
}

/// ```typescript
/// callback_21_35(left, right)
/// ```
pub fn distinct_callback_21_35(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_35")
}

/// ```typescript
/// callback_23_32(order, field, index)
/// ```
pub fn distinct_callback_21_35_callback_23_32(
    _order_1: &serde_json::Value,
    _field_2: &serde_json::Value,
    _index_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_32")
}

/// ```typescript
/// sortUnknown(entries: readonly SupportOptimizerUnknown[]): SupportOptimizerUnknown[]
/// ```
pub fn sort_unknown(_entries_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortUnknown")
}

/// ```typescript
/// callback_28_28(entry)
/// ```
pub fn sort_unknown_callback_28_28(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_28")
}

/// ```typescript
/// sortConflicts(entries: readonly SupportOptimizerConflict[]): SupportOptimizerConflict[]
/// ```
pub fn sort_conflicts(
    _entries_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortConflicts")
}

/// ```typescript
/// callback_32_28(entry)
/// ```
pub fn sort_conflicts_callback_32_28(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_28")
}

/// ```typescript
/// evidenceIncomplete(unknown: readonly SupportOptimizerUnknown[], conflicts: readonly SupportOptimizerConflict[]): boolean
/// ```
pub fn evidence_incomplete(
    _unknown_1: &[serde_json::Value],
    _conflicts_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "evidenceIncomplete")
}

/// ```typescript
/// callback_40_18(entry)
/// ```
pub fn evidence_incomplete_callback_40_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_18")
}

/// ```typescript
/// callback_41_20(entry)
/// ```
pub fn evidence_incomplete_callback_41_20(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_20")
}

/// ```typescript
/// statusOf(verdict: Verdict): SupportOptimizerResult["status"]
/// ```
pub fn status_of(_verdict_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "statusOf")
}

/// ```typescript
/// foundReason({ asOf, maxStates, exhausted, incomplete }: Verdict, days: number): string
/// ```
pub fn found_reason(_binding_1: &serde_json::Value, _days_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "foundReason")
}

/// ```typescript
/// reasonOf(verdict: Verdict): string
/// ```
pub fn reason_of(_verdict_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reasonOf")
}

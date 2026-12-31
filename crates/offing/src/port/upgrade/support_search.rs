//! Scaffold for `src/upgrade/support-search.ts`.

const SOURCE: &str = "src/upgrade/support-search.ts";

/// ```typescript
/// compatibleTuple(rows: CompiledRows, selections: readonly Candidate[]): boolean
/// ```
pub fn compatible_tuple(
    _rows_1: &serde_json::Value,
    _selections_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "compatibleTuple")
}

/// ```typescript
/// callback_22_48(candidate)
/// ```
pub fn compatible_tuple_callback_22_48(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_48")
}

/// ```typescript
/// callback_23_27(candidate)
/// ```
pub fn compatible_tuple_callback_23_27(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_27")
}

/// ```typescript
/// callback_26_28(row)
/// ```
pub fn compatible_tuple_callback_23_27_callback_26_28(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_28")
}

/// ```typescript
/// callback_27_30(requirement)
/// ```
pub fn compatible_tuple_callback_23_27_callback_26_28_callback_27_30(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_30")
}

/// ```typescript
/// jointWindow(selections: readonly Candidate[], asOf: string): { window: Interval; limiting: Candidate } | undefined
/// ```
pub fn joint_window(
    _selections_1: &[serde_json::Value],
    _as_of_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "jointWindow")
}

/// ```typescript
/// callback_46_28({ interval })
/// ```
pub fn joint_window_callback_46_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_28")
}

/// ```typescript
/// callback_46_69(a, b)
/// ```
pub fn joint_window_callback_46_69(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_69")
}

/// ```typescript
/// callback_47_26({ interval })
/// ```
pub fn joint_window_callback_47_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_26")
}

/// ```typescript
/// callback_47_65(a, b)
/// ```
pub fn joint_window_callback_47_65(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_65")
}

/// ```typescript
/// callback_50_13(entry)
/// ```
pub fn joint_window_callback_50_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_13")
}

/// ```typescript
/// callback_51_10(entry)
/// ```
pub fn joint_window_callback_51_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_10")
}

/// ```typescript
/// callback_52_11(left, right)
/// ```
pub fn joint_window_callback_52_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_11")
}

/// ```typescript
/// evaluate(context: SearchContext, selections: readonly Candidate[]): SupportOptimizerTuple | undefined
/// ```
pub fn evaluate(
    _context_1: &serde_json::Value,
    _selections_2: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "evaluate")
}

/// ```typescript
/// callback_60_40(left, right)
/// ```
pub fn evaluate_callback_60_40(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_40")
}

/// ```typescript
/// callback_61_38(candidate)
/// ```
pub fn evaluate_callback_61_38(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_38")
}

/// ```typescript
/// callback_67_27(candidate)
/// ```
pub fn evaluate_callback_67_27(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_27")
}

/// ```typescript
/// callback_68_27({ purl, version })
/// ```
pub fn evaluate_callback_68_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_27")
}

/// ```typescript
/// callback_72_30(candidate)
/// ```
pub fn evaluate_callback_72_30(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_30")
}

/// ```typescript
/// compareTuples(left: SupportOptimizerTuple, right: SupportOptimizerTuple): number
/// ```
pub fn compare_tuples(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareTuples")
}

/// ```typescript
/// searchTuples(context: SearchContext): SearchOutcome
/// ```
pub fn search_tuples(_context_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "searchTuples")
}

/// ```typescript
/// callback_89_5(left, right)
/// ```
pub fn search_tuples_callback_89_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_5")
}

/// ```typescript
/// search(index: number): void
/// ```
pub fn search_tuples_search(_index_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "search")
}

/// ```typescript
/// callback_115_21(entry)
/// ```
pub fn search_tuples_callback_115_21(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_21")
}

/// ```typescript
/// callback_116_49(tuple, index)
/// ```
pub fn search_tuples_callback_116_49(
    _tuple_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_49")
}

//! Scaffold for `src/scan-selectors.ts`.

const SOURCE: &str = "src/scan-selectors.ts";

/// ```typescript
/// unknownSelectors(selectors: string[]): Promise<string[]>
/// ```
pub fn unknown_selectors(_selectors_1: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "unknownSelectors")
}

/// ```typescript
/// callback_7_41(value)
/// ```
pub fn unknown_selectors_callback_7_41(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_7_41")
}

/// ```typescript
/// selectorValues(): Promise<Set<string>>
/// ```
pub fn selector_values() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectorValues")
}

/// ```typescript
/// callback_12_55(detector)
/// ```
pub fn selector_values_callback_12_55(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_55")
}

/// ```typescript
/// selectorValuesSummary(): Promise<string>
/// ```
pub fn selector_values_summary() -> crate::StubResult<String> {
    crate::stub(SOURCE, "selectorValuesSummary")
}

/// ```typescript
/// callback_22_43(detector)
/// ```
pub fn selector_values_summary_callback_22_43(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_43")
}

/// ```typescript
/// callback_23_59(rule)
/// ```
pub fn selector_values_summary_callback_23_59(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_59")
}

/// ```typescript
/// callback_24_5(left, right)
/// ```
pub fn selector_values_summary_callback_24_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_5")
}

/// ```typescript
/// callback_27_13(value, index, all)
/// ```
pub fn selector_values_summary_callback_27_13(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _all_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_13")
}

/// ```typescript
/// callback_28_11(left, right)
/// ```
pub fn selector_values_summary_callback_28_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_11")
}

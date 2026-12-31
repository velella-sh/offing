//! Scaffold for `src/detectors/ruby/parse-ruby-requirement.ts`.

const SOURCE: &str = "src/detectors/ruby/parse-ruby-requirement.ts";

/// ```typescript
/// callback_14_35(minor)
/// ```
pub fn callback_14_35(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_35")
}

/// ```typescript
/// callback_15_26(minor)
/// ```
pub fn callback_15_26(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_26")
}

/// ```typescript
/// compare(left: Version, right: Version): number
/// ```
pub fn compare(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// clauseRange(clause: string): Range | null | undefined
/// ```
pub fn clause_range(_clause_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "clauseRange")
}

/// ```typescript
/// operatorRange(operator: string, lo: Version, next: Version, exact: Version, pessimistic: Version): Range | null
/// ```
pub fn operator_range(
    _operator_1: &str,
    _lo_2: &serde_json::Value,
    _next_3: &serde_json::Value,
    _exact_4: &serde_json::Value,
    _pessimistic_5: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "operatorRange")
}

/// ```typescript
/// allowedRubyLines(requirements: readonly string[]): string[] | undefined
/// ```
pub fn allowed_ruby_lines(_requirements_1: &[String]) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "allowedRubyLines")
}

/// ```typescript
/// callback_77_5([major, minor])
/// ```
pub fn allowed_ruby_lines_callback_77_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_5")
}

/// ```typescript
/// callback_78_9([major, minor])
/// ```
pub fn allowed_ruby_lines_callback_78_9(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_9")
}

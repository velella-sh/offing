//! Scaffold for `src/detectors/dart/parse-dart-constraint.ts`.

const SOURCE: &str = "src/detectors/dart/parse-dart-constraint.ts";

/// ```typescript
/// callback_15_43(minor)
/// ```
pub fn callback_15_43(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_43")
}

/// ```typescript
/// callback_16_57(minor)
/// ```
pub fn callback_16_57(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_57")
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
/// wild(text: string | undefined): boolean
/// ```
pub fn clause_range_wild(_text_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "wild")
}

/// ```typescript
/// operatorRange(operator: string, lo: Version, next: Version, tilde: Version, caret: Version): Range | null
/// ```
pub fn operator_range(
    _operator_1: &str,
    _lo_2: &serde_json::Value,
    _next_3: &serde_json::Value,
    _tilde_4: &serde_json::Value,
    _caret_5: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "operatorRange")
}

/// ```typescript
/// groupRange(group: string): Range | undefined
/// ```
pub fn group_range(_group_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "groupRange")
}

/// ```typescript
/// linesIn(range: Range): string[]
/// ```
pub fn lines_in(_range_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "linesIn")
}

/// ```typescript
/// callback_80_29([major, minor])
/// ```
pub fn lines_in_callback_80_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_29")
}

/// ```typescript
/// callback_84_10([major, minor])
/// ```
pub fn lines_in_callback_84_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_10")
}

/// ```typescript
/// allowedDartLines(constraint: string): string[] | undefined
/// ```
pub fn allowed_dart_lines(_constraint_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "allowedDartLines")
}

/// ```typescript
/// callback_101_23(a, b)
/// ```
pub fn allowed_dart_lines_callback_101_23(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_23")
}

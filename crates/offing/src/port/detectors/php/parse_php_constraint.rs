//! Scaffold for `src/detectors/php/parse-php-constraint.ts`.

const SOURCE: &str = "src/detectors/php/parse-php-constraint.ts";

/// ```typescript
/// callback_13_26(minor)
/// ```
pub fn callback_13_26(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_26")
}

/// ```typescript
/// callback_14_29(minor)
/// ```
pub fn callback_14_29(_minor_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_29")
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
/// expandHyphen(group: string): string
/// ```
pub fn expand_hyphen(_group_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "expandHyphen")
}

/// ```typescript
/// linesIn(range: Range): string[]
/// ```
pub fn lines_in(_range_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "linesIn")
}

/// ```typescript
/// callback_88_29([major, minor])
/// ```
pub fn lines_in_callback_88_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_29")
}

/// ```typescript
/// callback_92_10([major, minor])
/// ```
pub fn lines_in_callback_92_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_10")
}

/// ```typescript
/// allowedPhpLines(constraint: string): string[] | undefined
/// ```
pub fn allowed_php_lines(_constraint_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "allowedPhpLines")
}

/// ```typescript
/// callback_104_57(a, b)
/// ```
pub fn allowed_php_lines_callback_104_57(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_57")
}

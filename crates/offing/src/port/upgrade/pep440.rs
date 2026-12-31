//! Scaffold for `src/upgrade/pep440.ts`.

const SOURCE: &str = "src/upgrade/pep440.ts";

/// ```typescript
/// preStage(label: string): number
/// ```
pub fn pre_stage(_label_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "preStage")
}

/// ```typescript
/// optionalNumber(value: string | undefined): number
/// ```
pub fn optional_number(_value_1: Option<&str>) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "optionalNumber")
}

/// ```typescript
/// parseVersion(text: string): ParsedVersion | undefined
/// ```
pub fn parse_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseVersion")
}

/// ```typescript
/// callback_32_43(part)
/// ```
pub fn parse_version_callback_32_43(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_43")
}

/// ```typescript
/// callback_33_20(part)
/// ```
pub fn parse_version_callback_33_20(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_20")
}

/// ```typescript
/// compareNumbers(left: readonly number[], right: readonly number[]): number
/// ```
pub fn compare_numbers(_left_1: &[f64], _right_2: &[f64]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareNumbers")
}

/// ```typescript
/// preKey(version: ParsedVersion): readonly [number, number, number]
/// ```
pub fn pre_key(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "preKey")
}

/// ```typescript
/// compareVersions(left: ParsedVersion, right: ParsedVersion): number
/// ```
pub fn compare_versions(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareVersions")
}

/// ```typescript
/// incrementLast(release: readonly number[]): number[]
/// ```
pub fn increment_last(_release_1: &[f64]) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "incrementLast")
}

/// ```typescript
/// callback_83_19(value, index)
/// ```
pub fn increment_last_callback_83_19(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_19")
}

/// ```typescript
/// caretUpper(release: readonly number[]): number[]
/// ```
pub fn caret_upper(_release_1: &[f64]) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "caretUpper")
}

/// ```typescript
/// callback_88_35(segment)
/// ```
pub fn caret_upper_callback_88_35(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_35")
}

/// ```typescript
/// callback_92_20(value, position)
/// ```
pub fn caret_upper_callback_92_20(
    _value_1: &serde_json::Value,
    _position_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_20")
}

/// ```typescript
/// tildeUpper(release: readonly number[]): number[]
/// ```
pub fn tilde_upper(_release_1: &[f64]) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "tildeUpper")
}

/// ```typescript
/// normalizeClause(text: string): string | undefined
/// ```
pub fn normalize_clause(_text_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "normalizeClause")
}

/// ```typescript
/// matchesAll(text: string, version: string): boolean | undefined
/// ```
pub fn matches_all(_text_1: &str, _version_2: &str) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "matchesAll")
}

/// ```typescript
/// callback_119_41(part)
/// ```
pub fn matches_all_callback_119_41(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_41")
}

/// ```typescript
/// callback_122_24(space: string, start: number, clause: string)
/// ```
pub fn matches_all_callback_119_41_callback_122_24(
    _space_1: &str,
    _start_2: f64,
    _clause_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_24")
}

/// ```typescript
/// callback_128_20(clause)
/// ```
pub fn matches_all_callback_128_20(
    _clause_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_20")
}

/// ```typescript
/// matchesSpecifier(specifier: string, versionText: string): boolean | undefined
/// ```
pub fn matches_specifier(
    _specifier_1: &str,
    _version_text_2: &str,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "matchesSpecifier")
}

/// ```typescript
/// callback_147_25(alternative)
/// ```
pub fn matches_specifier_callback_147_25(
    _alternative_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_25")
}

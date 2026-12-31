//! Scaffold for `src/fix/codemods/packages/ranges.ts`.

const SOURCE: &str = "src/fix/codemods/packages/ranges.ts";

/// ```typescript
/// successorRange(range: VersRange, join: string): string | undefined
/// ```
pub fn successor_range(
    _range_1: &serde_json::Value,
    _join_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "successorRange")
}

/// ```typescript
/// callback_9_10({ comparator, version })
/// ```
pub fn successor_range_callback_9_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_9_10")
}

/// ```typescript
/// npmRange(original: string, vers: string): string | undefined
/// ```
pub fn npm_range(_original_1: &str, _vers_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "npmRange")
}

/// ```typescript
/// prefixedRange(target: string, style: string): string | undefined
/// ```
pub fn prefixed_range(_target_1: &str, _style_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "prefixedRange")
}

/// ```typescript
/// pythonRange(original: string, vers: string, poetry = false): string | undefined
/// ```
pub fn python_range(
    _original_1: &str,
    _vers_2: &str,
    _poetry_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pythonRange")
}

/// ```typescript
/// callback_43_59({ version })
/// ```
pub fn python_range_callback_43_59(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_59")
}

/// ```typescript
/// callback_50_35(_, index)
/// ```
pub fn python_range_callback_50_35(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_35")
}

/// ```typescript
/// callback_54_30(clause, index)
/// ```
pub fn python_range_callback_54_30(
    _clause_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_30")
}

/// ```typescript
/// formatPythonClauses(versions: string[], range: VersRange): string[] | undefined
/// ```
pub fn format_python_clauses(
    _versions_1: &[String],
    _range_2: &serde_json::Value,
) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "formatPythonClauses")
}

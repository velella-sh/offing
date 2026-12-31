//! Scaffold for `src/usage/dart.ts`.

const SOURCE: &str = "src/usage/dart.ts";

/// ```typescript
/// lineAt(lines: readonly string[], index: number): string
/// ```
pub fn line_at(_lines_1: &[String], _index_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// firstSegment(value: string): string
/// ```
pub fn first_segment(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "firstSegment")
}

/// ```typescript
/// dartImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn dart_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dartImports")
}

//! Scaffold for `src/usage/import-readers.ts`.

const SOURCE: &str = "src/usage/import-readers.ts";

/// ```typescript
/// readImportsPerLine(hint: RegExp, read: (line: string, lineNumber: number) => ImportReference[]): ImportReader
/// ```
pub fn read_imports_per_line(
    _hint_1: &serde_json::Value,
    _read_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readImportsPerLine")
}

/// ```typescript
/// callback_16_10(lines, maskedLines)
/// ```
pub fn read_imports_per_line_callback_16_10(
    _lines_1: &serde_json::Value,
    _masked_lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_10")
}

/// ```typescript
/// callback_17_19(line, index)
/// ```
pub fn read_imports_per_line_callback_16_10_callback_17_19(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_19")
}

/// ```typescript
/// fileImports(language: SourceLanguage, lines: readonly string[], maskedLines: readonly string[], uses: ReturnType<typeof phpUses> | undefined): ImportReference[]
/// ```
pub fn file_imports(
    _language_1: &crate::types::SourceLanguage,
    _lines_2: &[String],
    _masked_lines_3: &[String],
    _uses_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "fileImports")
}

/// ```typescript
/// callback_43_36(hit)
/// ```
pub fn file_imports_callback_43_36(
    _hit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_36")
}

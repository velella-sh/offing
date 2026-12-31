//! Scaffold for `src/fix/codemods/shared/source.ts`.

const SOURCE: &str = "src/fix/codemods/shared/source.ts";

/// ```typescript
/// insideRepository(root: string, path: string): string | undefined
/// ```
pub fn inside_repository(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "insideRepository")
}

/// ```typescript
/// readRepositoryText(root: string, path: string, noun = "source file"): Promise<{ text: string } | { reason: string }>
/// ```
pub fn read_repository_text(
    _root_1: &str,
    _path_2: &str,
    _noun_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRepositoryText")
}

/// ```typescript
/// callback_25_55()
/// ```
pub fn read_repository_text_callback_25_55() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_55")
}

/// ```typescript
/// newlineReason(text: string, noun = "source file"): string | undefined
/// ```
pub fn newline_reason(
    _text_1: &str,
    _noun_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "newlineReason")
}

/// ```typescript
/// readRepositoryFile(root: string, path: string, noun = "source file"): Promise<{ text: string } | { reason: string }>
/// ```
pub fn read_repository_file(
    _root_1: &str,
    _path_2: &str,
    _noun_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRepositoryFile")
}

/// ```typescript
/// readParseableFile(root: string, path: string, language: SourceLanguage): Promise<{ text: string; grammar: NonNullable<ReturnType<typeof grammarFor>> } | { reason: string }>
/// ```
pub fn read_parseable_file(
    _root_1: &str,
    _path_2: &str,
    _language_3: &crate::types::SourceLanguage,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readParseableFile")
}

/// ```typescript
/// offsetOf(source: string, line: number, column: number): number
/// ```
pub fn offset_of(_source_1: &str, _line_2: f64, _column_3: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "offsetOf")
}

/// ```typescript
/// locate(source: string, offset: number): { line: number; column: number }
/// ```
pub fn locate(_source_1: &str, _offset_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "locate")
}

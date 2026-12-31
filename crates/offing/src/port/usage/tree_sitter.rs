//! Scaffold for `src/usage/tree-sitter.ts`.

const SOURCE: &str = "src/usage/tree-sitter.ts";

/// ```typescript
/// loadPayload(directory: string, file: string): Promise<Uint8Array>
/// ```
pub fn load_payload(_directory_1: &str, _file_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadPayload")
}

/// ```typescript
/// loadRuntime(): Promise<{ module: TreeSitter; directory: string }>
/// ```
pub fn load_runtime() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadRuntime")
}

/// ```typescript
/// callback_50_16()
/// ```
pub fn load_runtime_callback_50_16() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_16")
}

/// ```typescript
/// locateFile(file: string)
/// ```
pub fn load_runtime_callback_50_16_locate_file(
    _file_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "locateFile")
}

/// ```typescript
/// callback_59_17()
/// ```
pub fn load_runtime_callback_59_17() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_17")
}

/// ```typescript
/// loadLanguage(grammar: TreeSitterGrammar): Promise<Language>
/// ```
pub fn load_language(_grammar_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadLanguage")
}

/// ```typescript
/// callback_68_35({ module, directory })
/// ```
pub fn load_language_callback_68_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_35")
}

/// ```typescript
/// callback_72_20()
/// ```
pub fn load_language_callback_72_20() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_20")
}

/// ```typescript
/// loadQuery(grammar: TreeSitterGrammar, ...names: string[]): Promise<Query>
/// ```
pub fn load_query(
    _grammar_1: &serde_json::Value,
    _names_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadQuery")
}

/// ```typescript
/// callback_90_29(name)
/// ```
pub fn load_query_callback_90_29(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_29")
}

/// ```typescript
/// callback_91_13([{ module }, language, sources])
/// ```
pub fn load_query_callback_91_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_13")
}

/// ```typescript
/// callback_93_17()
/// ```
pub fn load_query_callback_93_17() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_17")
}

/// ```typescript
/// grammarFor(language: SourceLanguage, path: string): TreeSitterGrammar | undefined
/// ```
pub fn grammar_for(
    _language_1: &crate::types::SourceLanguage,
    _path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "grammarFor")
}

/// ```typescript
/// parseSource(grammar: TreeSitterGrammar, source: string, budgetMilliseconds = parseBudgetMilliseconds): Promise<Tree | undefined>
/// ```
pub fn parse_source(
    _grammar_1: &serde_json::Value,
    _source_2: &str,
    _budget_milliseconds_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseSource")
}

/// ```typescript
/// progressCallback()
/// ```
pub fn parse_source_progress_callback() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "progressCallback")
}

/// ```typescript
/// lineLocator(source: string): (offset: number) => { line: number; column: number }
/// ```
pub fn line_locator(_source_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineLocator")
}

/// ```typescript
/// callback_137_10(offset)
/// ```
pub fn line_locator_callback_137_10(
    _offset_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_10")
}

/// ```typescript
/// lineExcerpt(lines: readonly string[], line: number): string
/// ```
pub fn line_excerpt(_lines_1: &[String], _line_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lineExcerpt")
}

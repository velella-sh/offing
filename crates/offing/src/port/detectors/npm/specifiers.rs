//! Scaffold for `src/detectors/npm/specifiers.ts`.

const SOURCE: &str = "src/detectors/npm/specifiers.ts";

/// ```typescript
/// importSpecifiers(source: string, language: SourceLanguage): ImportSpecifiers
/// ```
pub fn import_specifiers(
    _source_1: &str,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "importSpecifiers")
}

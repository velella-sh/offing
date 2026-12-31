//! Scaffold for `src/usage/module-matches.ts`.

const SOURCE: &str = "src/usage/module-matches.ts";

/// ```typescript
/// moduleMatches(actual: string, expected: string, language: SourceLanguage): boolean
/// ```
pub fn module_matches(
    _actual_1: &str,
    _expected_2: &str,
    _language_3: &crate::types::SourceLanguage,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "moduleMatches")
}

/// ```typescript
/// normalize(value: string): string
/// ```
pub fn module_matches_normalize(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalize")
}

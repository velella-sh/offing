//! Scaffold for `src/detectors/php/parse-wordpress.ts`.

const SOURCE: &str = "src/detectors/php/parse-wordpress.ts";

/// ```typescript
/// headers(contents: string): WordPressDeclaration[]
/// ```
pub fn headers(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "headers")
}

/// ```typescript
/// parseWordPressReadme(contents: string): WordPressDeclaration[]
/// ```
pub fn parse_word_press_readme(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWordPressReadme")
}

/// ```typescript
/// parseWordPressPlugin(contents: string): WordPressDeclaration[]
/// ```
pub fn parse_word_press_plugin(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWordPressPlugin")
}

/// ```typescript
/// parseWordPressVersion(contents: string): WordPressDeclaration[]
/// ```
pub fn parse_word_press_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWordPressVersion")
}

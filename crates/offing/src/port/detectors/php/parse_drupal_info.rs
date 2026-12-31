//! Scaffold for `src/detectors/php/parse-drupal-info.ts`.

const SOURCE: &str = "src/detectors/php/parse-drupal-info.ts";

/// ```typescript
/// parseDrupalInfo(contents: string): { value: string; line: number } | undefined
/// ```
pub fn parse_drupal_info(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseDrupalInfo")
}

//! Scaffold for `src/usage/config-keys.ts`.

const SOURCE: &str = "src/usage/config-keys.ts";

/// ```typescript
/// configKeyMatch(line: string, matcher: ConfigUsageMatcher): number | undefined
/// ```
pub fn config_key_match(
    _line_1: &str,
    _matcher_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "configKeyMatch")
}

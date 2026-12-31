//! Scaffold for `src/detectors/ruby/parse-gemfile.ts`.

const SOURCE: &str = "src/detectors/ruby/parse-gemfile.ts";

/// ```typescript
/// tokenize(line: string): Token[] | undefined
/// ```
pub fn tokenize(_line_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "tokenize")
}

/// ```typescript
/// literal(token: Token | undefined): token is Token & { quoted: true }
/// ```
pub fn literal(_token_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// rubyDirectiveValue(requirements: Token[]): string | undefined
/// ```
pub fn ruby_directive_value(
    _requirements_1: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rubyDirectiveValue")
}

/// ```typescript
/// callback_100_35(token)
/// ```
pub fn ruby_directive_value_callback_100_35(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_35")
}

/// ```typescript
/// callback_101_23(value)
/// ```
pub fn ruby_directive_value_callback_101_23(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_23")
}

/// ```typescript
/// parseGemfile(contents: string): GemfileDeclaration[]
/// ```
pub fn parse_gemfile(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGemfile")
}

/// ```typescript
/// callback_125_15(token)
/// ```
pub fn parse_gemfile_callback_125_15(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_15")
}

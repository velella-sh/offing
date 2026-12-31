//! Scaffold for `src/detectors/ruby/parse-gemspec.ts`.

const SOURCE: &str = "src/detectors/ruby/parse-gemspec.ts";

/// ```typescript
/// literalAt(text: string): { value: string; rest: string } | "malformed" | undefined
/// ```
pub fn literal_at(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "literalAt")
}

/// ```typescript
/// assignmentValue(rhs: string): { value: string } | "malformed" | undefined
/// ```
pub fn assignment_value(_rhs_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "assignmentValue")
}

/// ```typescript
/// parseGemspec(contents: string): GemspecRubyVersionDeclaration[]
/// ```
pub fn parse_gemspec(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGemspec")
}

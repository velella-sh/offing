//! Scaffold for `src/detectors/elixir/parse-mix-exs.ts`.

const SOURCE: &str = "src/detectors/elixir/parse-mix-exs.ts";

/// ```typescript
/// parseMixExs(contents: string): MixExsDeclaration[]
/// ```
pub fn parse_mix_exs(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseMixExs")
}

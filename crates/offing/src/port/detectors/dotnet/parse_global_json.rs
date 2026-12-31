//! Scaffold for `src/detectors/dotnet/parse-global-json.ts`.

const SOURCE: &str = "src/detectors/dotnet/parse-global-json.ts";

/// ```typescript
/// parseGlobalJson(contents: string): SdkDeclaration[]
/// ```
pub fn parse_global_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGlobalJson")
}

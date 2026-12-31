//! Scaffold for `src/detectors/deno/parse-tool-versions.ts`.

const SOURCE: &str = "src/detectors/deno/parse-tool-versions.ts";

/// ```typescript
/// parseToolVersions(contents: string): DenoDeclaration[]
/// ```
pub fn parse_tool_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersions")
}

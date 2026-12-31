//! Scaffold for `src/detectors/scala/parse-build-sbt.ts`.

const SOURCE: &str = "src/detectors/scala/parse-build-sbt.ts";

/// ```typescript
/// parseBuildSbt(contents: string): BuildSbtDeclaration[]
/// ```
pub fn parse_build_sbt(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseBuildSbt")
}

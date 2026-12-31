//! Scaffold for `src/detectors/scala/parse-scala-version.ts`.

const SOURCE: &str = "src/detectors/scala/parse-scala-version.ts";

/// ```typescript
/// parseScalaVersion(contents: string): ScalaRuntimeDeclaration[]
/// ```
pub fn parse_scala_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseScalaVersion")
}

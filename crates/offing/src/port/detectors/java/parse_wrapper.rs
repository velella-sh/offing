//! Scaffold for `src/detectors/java/parse-wrapper.ts`.

const SOURCE: &str = "src/detectors/java/parse-wrapper.ts";

/// ```typescript
/// parseWrapper(contents: string): GradleWrapperDeclaration[]
/// ```
pub fn parse_wrapper(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWrapper")
}

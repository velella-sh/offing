//! Scaffold for `src/detectors/game-engines/parse-unity.ts`.

const SOURCE: &str = "src/detectors/game-engines/parse-unity.ts";

/// ```typescript
/// parseUnityVersion(contents: string): Declaration[]
/// ```
pub fn parse_unity_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseUnityVersion")
}

//! Scaffold for `src/detectors/container/parse-manifest.ts`.

const SOURCE: &str = "src/detectors/container/parse-manifest.ts";

/// ```typescript
/// parseManifestImages(contents: string): ComposeDeclaration[]
/// ```
pub fn parse_manifest_images(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseManifestImages")
}

/// ```typescript
/// Pair(_, pair)
/// ```
pub fn parse_manifest_images_pair(
    _unnamed_1: &serde_json::Value,
    _pair_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Pair")
}

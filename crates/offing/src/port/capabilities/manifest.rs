//! Scaffold for `src/capabilities/manifest.ts`.

const SOURCE: &str = "src/capabilities/manifest.ts";

/// ```typescript
/// assembleCapabilityManifest(parts: CapabilityManifestParts): CapabilityManifest
/// ```
pub fn assemble_capability_manifest(
    _parts_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "assembleCapabilityManifest")
}

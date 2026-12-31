//! Scaffold for `src/runtime-identity.ts`.

const SOURCE: &str = "src/runtime-identity.ts";

/// ```typescript
/// detectorIdentity(purl: string): string
/// ```
pub fn detector_identity(_purl_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detectorIdentity")
}

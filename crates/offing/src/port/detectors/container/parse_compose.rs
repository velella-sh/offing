//! Scaffold for `src/detectors/container/parse-compose.ts`.

const SOURCE: &str = "src/detectors/container/parse-compose.ts";

/// ```typescript
/// hasLocalBuild(service: unknown): boolean
/// ```
pub fn has_local_build(_service_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasLocalBuild")
}

/// ```typescript
/// parseCompose(contents: string): ComposeDeclaration[]
/// ```
pub fn parse_compose(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCompose")
}

/// ```typescript
/// Alias()
/// ```
pub fn parse_compose_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

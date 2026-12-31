//! Scaffold for `src/detectors/cpp/parse-vcpkg.ts`.

const SOURCE: &str = "src/detectors/cpp/parse-vcpkg.ts";

/// ```typescript
/// nonEmptyString(node: JsonNode | undefined): { value: string; line: number } | undefined
/// ```
pub fn non_empty_string(
    _node_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "nonEmptyString")
}

/// ```typescript
/// dependency(node: JsonNode): VcpkgDependencyDeclaration | undefined
/// ```
pub fn dependency(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "dependency")
}

/// ```typescript
/// parseVcpkgJson(contents: string): VcpkgDeclaration[]
/// ```
pub fn parse_vcpkg_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseVcpkgJson")
}

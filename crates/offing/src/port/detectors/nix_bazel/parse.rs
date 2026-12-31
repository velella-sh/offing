//! Scaffold for `src/detectors/nix-bazel/parse.ts`.

const SOURCE: &str = "src/detectors/nix-bazel/parse.ts";

/// ```typescript
/// text(node: JsonNode | undefined, key: string): string | undefined
/// ```
pub fn text(
    _node_1: Option<&serde_json::Value>,
    _key_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "text")
}

/// ```typescript
/// resolveInput(nodes: JsonNode | undefined, root: string, input: JsonNode, depth: number): string | undefined
/// ```
pub fn resolve_input(
    _nodes_1: Option<&serde_json::Value>,
    _root_2: &str,
    _input_3: &serde_json::Value,
    _depth_4: f64,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolveInput")
}

/// ```typescript
/// channelOf(original: JsonNode | undefined): NixBazelDeclaration | undefined
/// ```
pub fn channel_of(
    _original_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "channelOf")
}

/// ```typescript
/// parseFlakeLock(contents: string): NixBazelDeclaration[]
/// ```
pub fn parse_flake_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseFlakeLock")
}

/// ```typescript
/// callback_65_44({ value })
/// ```
pub fn parse_flake_lock_callback_65_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_44")
}

/// ```typescript
/// callback_66_29(name)
/// ```
pub fn parse_flake_lock_callback_66_29(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_29")
}

/// ```typescript
/// parseBazelVersion(contents: string): NixBazelDeclaration[]
/// ```
pub fn parse_bazel_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseBazelVersion")
}

/// ```typescript
/// parseModuleBazel(contents: string): NixBazelDeclaration[]
/// ```
pub fn parse_module_bazel(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseModuleBazel")
}

/// ```typescript
/// callback_87_5([, operator, major, minor, patch])
/// ```
pub fn parse_module_bazel_callback_87_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_5")
}

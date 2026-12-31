//! Scaffold for `src/detectors/kubernetes/parse-kustomize.ts`.

const SOURCE: &str = "src/detectors/kubernetes/parse-kustomize.ts";

/// ```typescript
/// stringAt(map: YAMLMap, key: string, lines: LineCounter): { text: string; line: number } | undefined
/// ```
pub fn string_at(
    _map_1: &serde_json::Value,
    _key_2: &str,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "stringAt")
}

/// ```typescript
/// isLocalPath(value: string): boolean
/// ```
pub fn is_local_path(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLocalPath")
}

/// ```typescript
/// entries(map: YAMLMap, key: string)
/// ```
pub fn entries(_map_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "entries")
}

/// ```typescript
/// readTarget(target: unknown, lines: LineCounter): ApiDeclaration | undefined
/// ```
pub fn read_target(
    _target_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readTarget")
}

/// ```typescript
/// readInlinePatch(node: unknown, lines: LineCounter): ApiDeclaration | undefined
/// ```
pub fn read_inline_patch(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readInlinePatch")
}

/// ```typescript
/// hasAlias(document: Document): boolean
/// ```
pub fn has_alias(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasAlias")
}

/// ```typescript
/// Alias()
/// ```
pub fn has_alias_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// isKustomization(root: YAMLMap): boolean
/// ```
pub fn is_kustomization(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isKustomization")
}

/// ```typescript
/// readResources(root: YAMLMap, lines: LineCounter): ResourceReference[]
/// ```
pub fn read_resources(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readResources")
}

/// ```typescript
/// readPatches(root: YAMLMap, lines: LineCounter): ApiDeclaration[]
/// ```
pub fn read_patches(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readPatches")
}

/// ```typescript
/// parseKustomization(contents: string): KustomizeDeclaration[]
/// ```
pub fn parse_kustomization(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseKustomization")
}

/// ```typescript
/// callback_157_78(left, right)
/// ```
pub fn parse_kustomization_callback_157_78(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_78")
}

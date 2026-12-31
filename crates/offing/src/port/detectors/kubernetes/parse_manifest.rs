//! Scaffold for `src/detectors/kubernetes/parse-manifest.ts`.

const SOURCE: &str = "src/detectors/kubernetes/parse-manifest.ts";

/// ```typescript
/// literal(map: YAMLMap, key: string, lines: LineCounter): { text: string; line: number } | undefined
/// ```
pub fn literal(
    _map_1: &serde_json::Value,
    _key_2: &str,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// readApiDeclaration(map: YAMLMap, lines: LineCounter): ApiDeclaration | undefined
/// ```
pub fn read_api_declaration(
    _map_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readApiDeclaration")
}

/// ```typescript
/// hasAlias(document: Document.Parsed): boolean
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
/// processMap(map: YAMLMap, lines: LineCounter, declarations: ApiDeclaration[], depth = 0): void
/// ```
pub fn process_map(
    _map_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _depth_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "processMap")
}

/// ```typescript
/// parseManifest(contents: string): ApiDeclaration[]
/// ```
pub fn parse_manifest(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseManifest")
}

/// ```typescript
/// callback_104_19(document)
/// ```
pub fn parse_manifest_callback_104_19(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_19")
}

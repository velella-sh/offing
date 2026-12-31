//! Scaffold for `src/detectors/kubernetes/parse-releases.ts`.

const SOURCE: &str = "src/detectors/kubernetes/parse-releases.ts";

/// ```typescript
/// add(result: ReleaseParseResult, chart: Field, version: Field, repository: Field): void
/// ```
pub fn add(
    _result_1: &serde_json::Value,
    _chart_2: &serde_json::Value,
    _version_3: &serde_json::Value,
    _repository_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// maps(node: unknown): YAMLMap[]
/// ```
pub fn maps(_node_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "maps")
}

/// ```typescript
/// callback_41_42(item): item is YAMLMap
/// ```
pub fn maps_callback_41_42(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_41_42")
}

/// ```typescript
/// child(node: unknown, key: string): unknown
/// ```
pub fn child(_node_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// documents(contents: string, lines: LineCounter): { roots: YAMLMap[]; broken: boolean }
/// ```
pub fn documents(
    _contents_1: &str,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "documents")
}

/// ```typescript
/// callback_54_25(document)
/// ```
pub fn documents_callback_54_25(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_25")
}

/// ```typescript
/// callback_55_23(document)
/// ```
pub fn documents_callback_55_23(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_23")
}

/// ```typescript
/// argoSources(root: YAMLMap, lines: LineCounter): unknown[]
/// ```
pub fn argo_sources(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "argoSources")
}

/// ```typescript
/// parseArgo(contents: string): ReleaseParseResult
/// ```
pub fn parse_argo(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseArgo")
}

/// ```typescript
/// repositories(roots: readonly YAMLMap[], lines: LineCounter): Map<string, { value: string; line: number }>
/// ```
pub fn repositories(
    _roots_1: &[serde_json::Value],
    _lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositories")
}

/// ```typescript
/// callback_88_37(root)
/// ```
pub fn repositories_callback_88_37(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_37")
}

/// ```typescript
/// parseHelmfile(contents: string): ReleaseParseResult
/// ```
pub fn parse_helmfile(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseHelmfile")
}

/// ```typescript
/// callback_109_39(root)
/// ```
pub fn parse_helmfile_callback_109_39(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_39")
}

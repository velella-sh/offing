//! Scaffold for `src/detectors/serverless/parse-serverless-yml.ts`.

const SOURCE: &str = "src/detectors/serverless/parse-serverless-yml.ts";

/// ```typescript
/// isDynamic(value: string): boolean
/// ```
pub fn is_dynamic(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDynamic")
}

/// ```typescript
/// isFloating(value: string): boolean
/// ```
pub fn is_floating(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFloating")
}

/// ```typescript
/// literal(map: YAMLMap, key: string, lines: LineCounter): RuntimeDeclaration | undefined
/// ```
pub fn literal(
    _map_1: &serde_json::Value,
    _key_2: &str,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// asMap(node: unknown): YAMLMap | undefined
/// ```
pub fn as_map(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asMap")
}

/// ```typescript
/// fromYaml(contents: string, read: (root: YAMLMap, lines: LineCounter) => RuntimeDeclaration[]): RuntimeDeclaration[]
/// ```
pub fn from_yaml(
    _contents_1: &str,
    _read_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "fromYaml")
}

/// ```typescript
/// serverlessRuntimes(root: YAMLMap, lines: LineCounter): RuntimeDeclaration[]
/// ```
pub fn serverless_runtimes(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "serverlessRuntimes")
}

/// ```typescript
/// parseServerlessYml(contents: string): RuntimeDeclaration[]
/// ```
pub fn parse_serverless_yml(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseServerlessYml")
}

/// ```typescript
/// parseAppYaml(contents: string): RuntimeDeclaration[]
/// ```
pub fn parse_app_yaml(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseAppYaml")
}

/// ```typescript
/// callback_107_29(root, lines)
/// ```
pub fn parse_app_yaml_callback_107_29(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_29")
}

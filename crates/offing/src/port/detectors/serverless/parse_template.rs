//! Scaffold for `src/detectors/serverless/parse-template.ts`.

const SOURCE: &str = "src/detectors/serverless/parse-template.ts";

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
/// globalRuntime(root: YAMLMap, lines: LineCounter): RuntimeDeclaration | undefined
/// ```
pub fn global_runtime(
    _root_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "globalRuntime")
}

/// ```typescript
/// isFunctionResource(resource: YAMLMap): boolean
/// ```
pub fn is_function_resource(_resource_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFunctionResource")
}

/// ```typescript
/// functionRuntime(node: unknown, lines: LineCounter): RuntimeDeclaration | undefined
/// ```
pub fn function_runtime(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "functionRuntime")
}

/// ```typescript
/// namedFunctions(contents: string): NamedFunction[]
/// ```
pub fn named_functions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "namedFunctions")
}

/// ```typescript
/// callback_82_43(item)
/// ```
pub fn named_functions_callback_82_43(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_43")
}

/// ```typescript
/// parseTemplate(contents: string): RuntimeDeclaration[]
/// ```
pub fn parse_template(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTemplate")
}

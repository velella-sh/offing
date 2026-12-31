//! Scaffold for `src/fix/codemods/shared/javascript.ts`.

const SOURCE: &str = "src/fix/codemods/shared/javascript.ts";

/// ```typescript
/// optionalCall(call: Node, callee: Node, source: string): boolean
/// ```
pub fn optional_call(
    _call_1: &serde_json::Value,
    _callee_2: &serde_json::Value,
    _source_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "optionalCall")
}

/// ```typescript
/// requiredModule(node: Node | null | undefined): string | undefined
/// ```
pub fn required_module(_node_1: Option<&serde_json::Value>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "requiredModule")
}

/// ```typescript
/// normalizeModule(module: string): string
/// ```
pub fn normalize_module(_module_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizeModule")
}

/// ```typescript
/// unquote(text: string): string
/// ```
pub fn unquote(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unquote")
}

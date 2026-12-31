//! Scaffold for `src/usage/csharp.ts`.

const SOURCE: &str = "src/usage/csharp.ts";

/// ```typescript
/// csharpImport(node: Node): GuardImport | undefined
/// ```
pub fn csharp_import(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "csharpImport")
}

/// ```typescript
/// callback_7_37(child)
/// ```
pub fn csharp_import_callback_7_37(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_7_37")
}

/// ```typescript
/// callback_8_39(child)
/// ```
pub fn csharp_import_callback_8_39(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_8_39")
}

/// ```typescript
/// csharpCall(node: Node): string | undefined
/// ```
pub fn csharp_call(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "csharpCall")
}

/// ```typescript
/// analyzeCsharpGuard(source: string): Promise<GuardSymbols | undefined>
/// ```
pub fn analyze_csharp_guard(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeCsharpGuard")
}

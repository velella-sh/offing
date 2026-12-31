//! Scaffold for `src/usage/go.ts`.

const SOURCE: &str = "src/usage/go.ts";

/// ```typescript
/// goImport(node: Node): GuardImport | undefined
/// ```
pub fn go_import(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "goImport")
}

/// ```typescript
/// analyzeGoGuard(source: string): Promise<GuardSymbols | undefined>
/// ```
pub fn analyze_go_guard(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeGoGuard")
}

/// ```typescript
/// callback_17_55(node)
/// ```
pub fn analyze_go_guard_callback_17_55(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_55")
}

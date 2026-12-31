//! Scaffold for `src/usage/java.ts`.

const SOURCE: &str = "src/usage/java.ts";

/// ```typescript
/// javaImport(node: Node): GuardImport | undefined
/// ```
pub fn java_import(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "javaImport")
}

/// ```typescript
/// callback_7_39(child)
/// ```
pub fn java_import_callback_7_39(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_7_39")
}

/// ```typescript
/// callback_8_31(child)
/// ```
pub fn java_import_callback_8_31(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_8_31")
}

/// ```typescript
/// javaCall(node: Node): string | undefined
/// ```
pub fn java_call(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "javaCall")
}

/// ```typescript
/// analyzeJavaGuard(source: string): Promise<GuardSymbols | undefined>
/// ```
pub fn analyze_java_guard(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeJavaGuard")
}

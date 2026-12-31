//! Scaffold for `src/fix/codemods/shared/ast.ts`.

const SOURCE: &str = "src/fix/codemods/shared/ast.ts";

/// ```typescript
/// namedChildNodes(node: Node): Node[]
/// ```
pub fn named_child_nodes(_node_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "namedChildNodes")
}

/// ```typescript
/// callback_5_36(child): child is Node
/// ```
pub fn named_child_nodes_callback_5_36(_child_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_5_36")
}

/// ```typescript
/// callsByCallee(root: Node, types: string | string[] = "call_expression"): Map<number, Node[]>
/// ```
pub fn calls_by_callee(
    _root_1: &serde_json::Value,
    _types_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callsByCallee")
}

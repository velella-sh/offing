//! Scaffold for `src/upgrade/lock-graph.ts`.

const SOURCE: &str = "src/upgrade/lock-graph.ts";

/// ```typescript
/// isRecord(value: unknown): value is RecordValue
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// object(value: unknown): RecordValue
/// ```
pub fn object(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// list(value: unknown): unknown[]
/// ```
pub fn list(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// lockedChain(graph: LockedGraph, id: string): string[] | undefined
/// ```
pub fn locked_chain(
    _graph_1: &serde_json::Value,
    _id_2: &str,
) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "lockedChain")
}

/// ```typescript
/// callback_26_21(node)
/// ```
pub fn locked_chain_callback_26_21(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_21")
}

/// ```typescript
/// sections(entry: RecordValue, names: readonly string[]): string[]
/// ```
pub fn sections(
    _entry_1: &serde_json::Value,
    _names_2: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "sections")
}

/// ```typescript
/// callback_30_36(name)
/// ```
pub fn sections_callback_30_36(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_36")
}

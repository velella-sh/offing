//! Scaffold for `src/ci-incremental-review/adapter.ts`.

const SOURCE: &str = "src/ci-incremental-review/adapter.ts";

/// ```typescript
/// fields(output: Buffer): string[]
/// ```
pub fn fields(_output_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "fields")
}

/// ```typescript
/// entries(repository: string, ref: string): Entry[]
/// ```
pub fn entries(_repository_1: &str, _ts_ref_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "entries")
}

/// ```typescript
/// callback_17_83(entry)
/// ```
pub fn entries_callback_17_83(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_83")
}

/// ```typescript
/// blobs(repository: string, objects: readonly string[]): string[]
/// ```
pub fn blobs(_repository_1: &str, _objects_2: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "blobs")
}

/// ```typescript
/// callback_29_22()
/// ```
pub fn blobs_callback_29_22() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_22")
}

/// ```typescript
/// tree(repository: string, listed: readonly Entry[], read: boolean): Map<string, string | undefined>
/// ```
pub fn tree(
    _repository_1: &str,
    _listed_2: &[serde_json::Value],
    _read_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tree")
}

/// ```typescript
/// callback_40_21({ path, mode })
/// ```
pub fn tree_callback_40_21(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_21")
}

/// ```typescript
/// callback_44_16({ object })
/// ```
pub fn tree_callback_44_16(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_16")
}

/// ```typescript
/// callback_46_64({ path })
/// ```
pub fn tree_callback_46_64(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_64")
}

/// ```typescript
/// callback_47_18({ path }, index)
/// ```
pub fn tree_callback_47_18(
    _binding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_18")
}

/// ```typescript
/// planIncrementalRange(repository: string, base: string, head: string): IncrementalPlan
/// ```
pub fn plan_incremental_range(
    _repository_1: &str,
    _base_2: &str,
    _head_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planIncrementalRange")
}

/// ```typescript
/// callback_65_47({ path, mode })
/// ```
pub fn plan_incremental_range_callback_65_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_47")
}

/// ```typescript
/// callback_67_54(path)
/// ```
pub fn plan_incremental_range_callback_67_54(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_54")
}

/// ```typescript
/// callback_71_37(path)
/// ```
pub fn plan_incremental_range_callback_71_37(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_37")
}

/// ```typescript
/// callback_71_85(path)
/// ```
pub fn plan_incremental_range_callback_71_85(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_85")
}

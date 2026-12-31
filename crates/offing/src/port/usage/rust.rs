//! Scaffold for `src/usage/rust.ts`.

const SOURCE: &str = "src/usage/rust.ts";

/// ```typescript
/// tokenAt(tokens: readonly string[], index: number): string
/// ```
pub fn token_at(_tokens_1: &[String], _index_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "tokenAt")
}

/// ```typescript
/// rustUseLeaves(text: string): RustLeaf[] | undefined
/// ```
pub fn rust_use_leaves(_text_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "rustUseLeaves")
}

/// ```typescript
/// parse(prefix: string[]): boolean
/// ```
pub fn rust_use_leaves_parse(_prefix_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// rustLeafReferences(leaf: RustLeaf, line: number, column: number): ImportReference[]
/// ```
pub fn rust_leaf_references(
    _leaf_1: &serde_json::Value,
    _line_2: f64,
    _column_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rustLeafReferences")
}

/// ```typescript
/// rustExternReference(body: string, line: number, column: number): ImportReference[]
/// ```
pub fn rust_extern_reference(
    _body_1: &str,
    _line_2: f64,
    _column_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rustExternReference")
}

/// ```typescript
/// rustImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn rust_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rustImports")
}

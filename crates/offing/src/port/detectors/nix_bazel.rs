//! Scaffold for `src/detectors/nix-bazel.ts`.

const SOURCE: &str = "src/detectors/nix-bazel.ts";

/// ```typescript
/// declares(value: string)
/// ```
pub fn declares(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declares")
}

/// ```typescript
/// declares(value: string)
/// ```
pub fn declares_2(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declares")
}

/// ```typescript
/// declares(value: string)
/// ```
pub fn declares_3(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declares")
}

/// ```typescript
/// isDeclarationFile(name: string): name is keyof typeof FILES
/// ```
pub fn is_declaration_file(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDeclarationFile")
}

/// ```typescript
/// declarationFiles(root: string): Promise<{ file: string; name: keyof typeof FILES }[]>
/// ```
pub fn declaration_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declarationFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn declaration_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_54_77()
/// ```
pub fn declaration_files_walk_callback_54_77() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_77")
}

/// ```typescript
/// callback_55_38(left, right)
/// ```
pub fn declaration_files_walk_callback_55_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_38")
}

/// ```typescript
/// contains(rule: RegistryV2Rule, version: string): boolean
/// ```
pub fn contains(_rule_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contains")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// callback_88_59()
/// ```
pub fn scan_callback_88_59() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_59")
}

/// ```typescript
/// callback_92_33(item)
/// ```
pub fn scan_callback_92_33(_item_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_33")
}

pub mod parse;

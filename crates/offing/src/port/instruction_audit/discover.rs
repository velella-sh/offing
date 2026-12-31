//! Scaffold for `src/instruction-audit/discover.ts`.

const SOURCE: &str = "src/instruction-audit/discover.ts";

/// ```typescript
/// instructionFamily(path: string, name: string): Family | undefined
/// ```
pub fn instruction_family(
    _path_1: &str,
    _name_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "instructionFamily")
}

/// ```typescript
/// ignores(directory: string, prefix: string, issues: InputIssue[]): Promise<string[]>
/// ```
pub fn ignores(
    _directory_1: &str,
    _prefix_2: &str,
    _issues_3: &[serde_json::Value],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ignores")
}

/// ```typescript
/// callback_33_40(error: NodeJS.ErrnoException)
/// ```
pub fn ignores_callback_33_40(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_40")
}

/// ```typescript
/// isIgnored(path: string, scopes: readonly IgnoreScope[]): boolean
/// ```
pub fn is_ignored(_path_1: &str, _scopes_2: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIgnored")
}

/// ```typescript
/// callback_54_22({ prefix, patterns })
/// ```
pub fn is_ignored_callback_54_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_22")
}

/// ```typescript
/// walk(directory: string, prefix = "", inherited: readonly IgnoreScope[] = []): Promise<void>
/// ```
pub fn instruction_discovery_walk(
    _directory_1: &str,
    _prefix_2: Option<&serde_json::Value>,
    _inherited_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_74_18(a, b)
/// ```
pub fn instruction_discovery_walk_callback_74_18(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_18")
}

/// ```typescript
/// visit(entry: Dirent, directory: string, path: string, scopes: readonly IgnoreScope[])
/// ```
pub fn instruction_discovery_visit(
    _entry_1: &serde_json::Value,
    _directory_2: &str,
    _path_3: &str,
    _scopes_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// discoverInstructions(target: string)
/// ```
pub fn discover_instructions(_target_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "discoverInstructions")
}

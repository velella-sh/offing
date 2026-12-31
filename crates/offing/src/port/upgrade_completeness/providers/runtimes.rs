//! Scaffold for `src/upgrade-completeness/providers/runtimes.ts`.

const SOURCE: &str = "src/upgrade-completeness/providers/runtimes.ts";

/// ```typescript
/// fileText(root: string, path: string): Promise<string | undefined>
/// ```
pub fn file_text(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fileText")
}

/// ```typescript
/// callback_17_40(error: NodeJS.ErrnoException)
/// ```
pub fn file_text_callback_17_40(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_40")
}

/// ```typescript
/// nodeDeclarations(contents: string): Declaration[]
/// ```
pub fn node_declarations(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodeDeclarations")
}

/// ```typescript
/// callback_38_50(key)
/// ```
pub fn node_declarations_callback_38_50(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_50")
}

/// ```typescript
/// pythonDeclarations(path: string, contents: string): Declaration[]
/// ```
pub fn python_declarations(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonDeclarations")
}

/// ```typescript
/// callback_48_13({ kind })
/// ```
pub fn python_declarations_callback_48_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_13")
}

/// ```typescript
/// callback_49_10({ value, line })
/// ```
pub fn python_declarations_callback_49_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_10")
}

/// ```typescript
/// pinDeclaration(contents: string): Declaration[]
/// ```
pub fn pin_declaration(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pinDeclaration")
}

/// ```typescript
/// callback_58_33(line)
/// ```
pub fn pin_declaration_callback_58_33(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_33")
}

/// ```typescript
/// declarations(path: string, contents: string): Declaration[]
/// ```
pub fn declarations(_path_1: &str, _contents_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declarations")
}

/// ```typescript
/// manifests(root: string, directories: readonly string[], runtime: Ecosystem): Promise<UpgradeOccurrence[]>
/// ```
pub fn manifests(
    _root_1: &str,
    _directories_2: &[String],
    _runtime_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifests")
}

/// ```typescript
/// callback_82_31(workspace)
/// ```
pub fn manifests_callback_82_31(
    _workspace_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_31")
}

/// ```typescript
/// callback_84_23(filename)
/// ```
pub fn manifests_callback_82_31_callback_84_23(
    _filename_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_23")
}

/// ```typescript
/// callback_89_13({ key, line, value }): UpgradeOccurrence
/// ```
pub fn manifests_callback_82_31_callback_84_23_callback_89_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_13")
}

/// ```typescript
/// runtimeOccurrences(root: string, workflows: readonly WorkflowSnapshot[])
/// ```
pub fn runtime_occurrences(
    _root_1: &str,
    _workflows_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeOccurrences")
}

/// ```typescript
/// callback_118_26(file)
/// ```
pub fn runtime_occurrences_callback_118_26(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_26")
}

/// ```typescript
/// realConfigs(root: string, files: readonly string[]): Promise<boolean>
/// ```
pub fn real_configs(_root_1: &str, _files_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "realConfigs")
}

/// ```typescript
/// callback_127_54(error: NodeJS.ErrnoException)
/// ```
pub fn real_configs_callback_127_54(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_54")
}

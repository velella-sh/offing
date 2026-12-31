//! Scaffold for `src/fix/codemods/packages/python.ts`.

const SOURCE: &str = "src/fix/codemods/packages/python.ts";

/// ```typescript
/// requirementRename(value: string, from: string, to: string, vers: string): string | undefined
/// ```
pub fn requirement_rename(
    _value_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "requirementRename")
}

/// ```typescript
/// requirementsManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string
/// ```
pub fn requirements_manifest_edit(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requirementsManifestEdit")
}

/// ```typescript
/// named(line: string)
/// ```
pub fn requirements_manifest_edit_named(_line_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "named")
}

/// ```typescript
/// callback_27_18([line])
/// ```
pub fn requirements_manifest_edit_callback_27_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_18")
}

/// ```typescript
/// callback_28_34([line])
/// ```
pub fn requirements_manifest_edit_callback_28_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_34")
}

/// ```typescript
/// dependencies(source: string): Map<string, DirectDependency> | undefined
/// ```
pub fn dependencies(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "dependencies")
}

/// ```typescript
/// projectCandidates(source: string, from: string, to: string, vers: string): Edit[]
/// ```
pub fn project_candidates(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "projectCandidates")
}

/// ```typescript
/// callback_44_71(token)
/// ```
pub fn project_candidates_callback_44_71(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_71")
}

/// ```typescript
/// poetryCandidates(source: string, from: string, to: string, vers: string): Edit[]
/// ```
pub fn poetry_candidates(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "poetryCandidates")
}

/// ```typescript
/// callback_53_49(match)
/// ```
pub fn poetry_candidates_callback_53_49(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_49")
}

/// ```typescript
/// pyprojectManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string
/// ```
pub fn pyproject_manifest_edit(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pyprojectManifestEdit")
}

/// ```typescript
/// callback_73_38(edit)
/// ```
pub fn pyproject_manifest_edit_callback_73_38(
    _edit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_38")
}

/// ```typescript
/// scriptDependencies(source: string): Map<string, DirectDependency> | undefined
/// ```
pub fn script_dependencies(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scriptDependencies")
}

/// ```typescript
/// scriptManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string
/// ```
pub fn script_manifest_edit(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scriptManifestEdit")
}

/// ```typescript
/// callback_94_49({ index })
/// ```
pub fn script_manifest_edit_callback_94_49(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_49")
}

/// ```typescript
/// callback_95_69(edit)
/// ```
pub fn script_manifest_edit_callback_95_69(
    _edit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_69")
}

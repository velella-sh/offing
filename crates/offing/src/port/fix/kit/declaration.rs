//! Scaffold for `src/fix/kit/declaration.ts`.

const SOURCE: &str = "src/fix/kit/declaration.ts";

/// ```typescript
/// callback_13_11(text)
/// ```
pub fn callback_13_11(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_11")
}

/// ```typescript
/// repositoryPath(path: string): boolean
/// ```
pub fn repository_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "repositoryPath")
}

/// ```typescript
/// callback_17_55(part)
/// ```
pub fn repository_path_callback_17_55(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_55")
}

/// ```typescript
/// callback_30_11(declaration)
/// ```
pub fn callback_30_11(_declaration_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_11")
}

/// ```typescript
/// replacementPatch(root: string, change: Declaration, findings: Finding[], refuse: Refuse | undefined): Promise<FilePatch[]>
/// ```
pub fn replacement_patch(
    _root_1: &str,
    _change_2: &serde_json::Value,
    _findings_3: &[crate::types::Finding],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "replacementPatch")
}

/// ```typescript
/// declarativeCodemod(change: Declaration)
/// ```
pub fn declarative_codemod(_change_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declarativeCodemod")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn declarative_codemod_plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// plan(result: Parameters<typeof trusted.plan>[0], refuse?: Refuse)
/// ```
pub fn declarative_codemod_plan_2(
    _result_1: &serde_json::Value,
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_72_55(finding)
/// ```
pub fn declarative_codemod_plan_callback_72_55(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_55")
}

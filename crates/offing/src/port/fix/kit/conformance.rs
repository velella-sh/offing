//! Scaffold for `src/fix/kit/conformance.ts`.

const SOURCE: &str = "src/fix/kit/conformance.ts";

/// ```typescript
/// apply(cwd: string, config: string, diff: string, options: readonly string[]): Promise<void>
/// ```
pub fn apply(
    _cwd_1: &str,
    _config_2: &str,
    _diff_3: &str,
    _options_4: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "apply")
}

/// ```typescript
/// callback_35_69([key])
/// ```
pub fn apply_callback_35_69(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_69")
}

/// ```typescript
/// callback_41_38()
/// ```
pub fn apply_callback_41_38() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_38")
}

/// ```typescript
/// assertTree(root: string, expected: ReadonlyMap<string, Buffer>, message: string): Promise<void>
/// ```
pub fn assert_tree(
    _root_1: &str,
    _expected_2: &serde_json::Value,
    _message_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertTree")
}

/// ```typescript
/// loadJson(file: string): Promise<unknown>
/// ```
pub fn load_json(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadJson")
}

/// ```typescript
/// loadTree(path: string): Promise<Map<string, Buffer>>
/// ```
pub fn load_tree(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadTree")
}

/// ```typescript
/// checkCase(path: string, workspace: string, plan: Planner): Promise<void>
/// ```
pub fn check_case(
    _path_1: &str,
    _workspace_2: &str,
    _plan_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkCase")
}

/// ```typescript
/// callback_71_39({ ruleId, path, line, reason })
/// ```
pub fn check_case_callback_71_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_39")
}

/// ```typescript
/// testCases(directory: string, plan: Planner): Promise<string[]>
/// ```
pub fn test_cases(
    _directory_1: &str,
    _plan_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "testCases")
}

/// ```typescript
/// callback_100_13(entry)
/// ```
pub fn test_cases_callback_100_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_13")
}

/// ```typescript
/// callback_101_10({ name })
/// ```
pub fn test_cases_callback_101_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_10")
}

/// ```typescript
/// planFixture(target: PlannerTarget): Planner
/// ```
pub fn plan_fixture(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planFixture")
}

/// ```typescript
/// callback_118_10(root)
/// ```
pub fn plan_fixture_callback_118_10(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_10")
}

/// ```typescript
/// testCodemod(directory: string): Promise<{ id: string; cases: string[] }>
/// ```
pub fn test_codemod(_directory_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "testCodemod")
}

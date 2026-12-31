//! Scaffold for `src/fix/python.ts`.

const SOURCE: &str = "src/fix/python.ts";

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_50_54([a], [b])
/// ```
pub fn plan_callback_50_54(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_54")
}

/// ```typescript
/// pythonTargets(findings: readonly Finding[]): Map<string, Finding[]>
/// ```
pub fn python_targets(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pythonTargets")
}

/// ```typescript
/// supportedPythonLine(result: ScanResult): Promise<string | undefined>
/// ```
pub fn supported_python_line(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "supportedPythonLine")
}

/// ```typescript
/// planFile(root: string, path: string, findings: readonly Finding[], supported: string, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _findings_3: &[crate::types::Finding],
    _supported_4: &str,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// decline(reason: string): undefined
/// ```
pub fn plan_file_decline(_reason_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_102_57()
/// ```
pub fn plan_file_callback_102_57() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_57")
}

/// ```typescript
/// callback_114_34(finding)
/// ```
pub fn plan_file_callback_114_34(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_34")
}

/// ```typescript
/// raisePyproject(before: string, findings: readonly Finding[], supported: string, refuse: Refuse | undefined): string
/// ```
pub fn raise_pyproject(
    _before_1: &str,
    _findings_2: &[crate::types::Finding],
    _supported_3: &str,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "raisePyproject")
}

/// ```typescript
/// decline(reason: string)
/// ```
pub fn raise_pyproject_decline(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_134_29(line)
/// ```
pub fn raise_pyproject_callback_134_29(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_29")
}

/// ```typescript
/// raiseNotebook(path: string, before: string, findings: readonly Finding[], supported: string, refuse: Refuse | undefined): FilePatch | undefined
/// ```
pub fn raise_notebook(
    _path_1: &str,
    _before_2: &str,
    _findings_3: &[crate::types::Finding],
    _supported_4: &str,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "raiseNotebook")
}

/// ```typescript
/// callback_155_34({ location })
/// ```
pub fn raise_notebook_callback_155_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_34")
}

/// ```typescript
/// callback_156_41({ location })
/// ```
pub fn raise_notebook_callback_156_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_41")
}

/// ```typescript
/// raiseScript(path: string, before: string, findings: readonly Finding[], supported: string, refuse: Refuse | undefined): FilePatch | undefined
/// ```
pub fn raise_script(
    _path_1: &str,
    _before_2: &str,
    _findings_3: &[crate::types::Finding],
    _supported_4: &str,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "raiseScript")
}

/// ```typescript
/// isTable(value: unknown): value is object
/// ```
pub fn is_table(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTable")
}

/// ```typescript
/// refuseUnchangedLines(findings: readonly Finding[], original: readonly string[], after: readonly string[], supported: string, refuse: Refuse | undefined): void
/// ```
pub fn refuse_unchanged_lines(
    _findings_1: &[crate::types::Finding],
    _original_2: &[String],
    _after_3: &[String],
    _supported_4: &str,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseUnchangedLines")
}

/// ```typescript
/// raiseLine(line: string, state: { project: boolean }, target: string): string
/// ```
pub fn raise_line(
    _line_1: &str,
    _state_2: &serde_json::Value,
    _target_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "raiseLine")
}

/// ```typescript
/// parseBound(clause: string): PythonBound | undefined
/// ```
pub fn parse_bound(_clause_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseBound")
}

/// ```typescript
/// parseBounds(value: string): PythonBound[] | undefined
/// ```
pub fn parse_bounds(_value_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "parseBounds")
}

/// ```typescript
/// excludesRelease(bound: PythonBound, release: string): boolean
/// ```
pub fn excludes_release(_bound_1: &serde_json::Value, _release_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "excludesRelease")
}

/// ```typescript
/// refusalReason(line: string | undefined, target: string): string | undefined
/// ```
pub fn refusal_reason(_line_1: Option<&str>, _target_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalReason")
}

/// ```typescript
/// callback_278_19(bound)
/// ```
pub fn refusal_reason_callback_278_19(
    _bound_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_19")
}

/// ```typescript
/// raiseLowerBound(value: string, target: string): string
/// ```
pub fn raise_lower_bound(_value_1: &str, _target_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "raiseLowerBound")
}

/// ```typescript
/// callback_289_19(bound)
/// ```
pub fn raise_lower_bound_callback_289_19(
    _bound_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_289_19")
}

/// ```typescript
/// callback_291_10(clause, index)
/// ```
pub fn raise_lower_bound_callback_291_10(
    _clause_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_291_10")
}

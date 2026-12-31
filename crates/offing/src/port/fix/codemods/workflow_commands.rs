//! Scaffold for `src/fix/codemods/workflow-commands.ts`.

const SOURCE: &str = "src/fix/codemods/workflow-commands.ts";

/// ```typescript
/// echoArgument(script: string): { body: string; quote: string } | { reason: string }
/// ```
pub fn echo_argument(_script_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "echoArgument")
}

/// ```typescript
/// rewrite(entry: WorkflowRunLine, command: WorkflowCommand): Rewrite
/// ```
pub fn rewrite(
    _entry_1: &serde_json::Value,
    _command_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// targets(findings: readonly Finding[]): Map<string, Finding[]>
/// ```
pub fn targets(_findings_1: &[crate::types::Finding]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targets")
}

/// ```typescript
/// editFinding(finding: Finding, entries: WorkflowRunLine[], refuse?: Refuse): { start: number; end: number; text: string } | undefined
/// ```
pub fn edit_finding(
    _finding_1: &crate::types::Finding,
    _entries_2: &[serde_json::Value],
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "editFinding")
}

/// ```typescript
/// callback_76_30(entry)
/// ```
pub fn edit_finding_callback_76_30(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_30")
}

/// ```typescript
/// callback_78_48(command)
/// ```
pub fn edit_finding_callback_78_48(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_48")
}

/// ```typescript
/// planFile(root: string, path: string, findings: Finding[], refuse?: Refuse): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _findings_3: &[crate::types::Finding],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// callback_111_14(finding)
/// ```
pub fn plan_file_callback_111_14(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_14")
}

/// ```typescript
/// callback_115_11(a, b)
/// ```
pub fn plan_file_callback_115_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_11")
}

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
/// callback_132_71([a], [b])
/// ```
pub fn plan_callback_132_71(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_71")
}

/// ```typescript
/// echoOptionRisk(value: string, quote: string): boolean
/// ```
pub fn echo_option_risk(_value_1: &str, _quote_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "echoOptionRisk")
}

//! Scaffold for `src/detectors/github-actions-workflow-commands.ts`.

const SOURCE: &str = "src/detectors/github-actions-workflow-commands.ts";

/// ```typescript
/// withoutComment(line: string): string
/// ```
pub fn without_comment(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withoutComment")
}

/// ```typescript
/// commandsOnLine(script: string): WorkflowCommand[]
/// ```
pub fn commands_on_line(_script_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "commandsOnLine")
}

/// ```typescript
/// defaultShell(map: YAMLMap): unknown
/// ```
pub fn default_shell(_map_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defaultShell")
}

/// ```typescript
/// runnerShell(job: YAMLMap): string
/// ```
pub fn runner_shell(_job_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runnerShell")
}

/// ```typescript
/// stepRuns(steps: unknown, shell: unknown): Array<{ run: Scalar<string>; shell: string }>
/// ```
pub fn step_runs(
    _steps_1: &serde_json::Value,
    _shell_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepRuns")
}

/// ```typescript
/// callback_70_30(step)
/// ```
pub fn step_runs_callback_70_30(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_30")
}

/// ```typescript
/// runsIn(map: YAMLMap, composite: boolean): Array<{ run: Scalar<string>; shell: string }>
/// ```
pub fn runs_in(
    _map_1: &serde_json::Value,
    _composite_2: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runsIn")
}

/// ```typescript
/// callback_86_29({ value: job })
/// ```
pub fn runs_in_callback_86_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_29")
}

/// ```typescript
/// runLines(run: Scalar<string>, shell: string, contents: string, counter: LineCounter): WorkflowRunLine[]
/// ```
pub fn run_lines(
    _run_1: &serde_json::Value,
    _shell_2: &str,
    _contents_3: &str,
    _counter_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runLines")
}

/// ```typescript
/// callback_114_34(text, index)
/// ```
pub fn run_lines_callback_114_34(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_34")
}

/// ```typescript
/// balancedQuotes(line: string): boolean
/// ```
pub fn balanced_quotes(_line_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "balancedQuotes")
}

/// ```typescript
/// workflowRunLines(contents: string, composite: boolean): WorkflowRunLine[]
/// ```
pub fn workflow_run_lines(
    _contents_1: &str,
    _composite_2: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowRunLines")
}

/// ```typescript
/// callback_157_55({ run, shell })
/// ```
pub fn workflow_run_lines_callback_157_55(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_55")
}

/// ```typescript
/// workflowRunScripts(contents: string): WorkflowRunScript[]
/// ```
pub fn workflow_run_scripts(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowRunScripts")
}

/// ```typescript
/// callback_176_76({ run, shell })
/// ```
pub fn workflow_run_scripts_callback_176_76(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_76")
}

/// ```typescript
/// isWorkflowCommandPath(path: string): boolean
/// ```
pub fn is_workflow_command_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWorkflowCommandPath")
}

/// ```typescript
/// workflowCommandFindings(root: string, nodeLegacy?: RegistryV2Rule): Promise<DetectorFinding[]>
/// ```
pub fn workflow_command_findings(
    _root_1: &str,
    _node_legacy_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "workflowCommandFindings")
}

/// ```typescript
/// include(language)
/// ```
pub fn workflow_command_findings_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_203_13(file)
/// ```
pub fn workflow_command_findings_callback_203_13(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_13")
}

/// ```typescript
/// callback_204_11(a, b)
/// ```
pub fn workflow_command_findings_callback_204_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_204_11")
}

/// ```typescript
/// callback_207_54(segment)
/// ```
pub fn workflow_command_findings_callback_207_54(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_54")
}

/// ```typescript
/// callback_213_33(rule)
/// ```
pub fn workflow_command_findings_callback_213_33(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_33")
}

/// ```typescript
/// isWorkflowCommand(value: string): value is WorkflowCommand
/// ```
pub fn is_workflow_command(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWorkflowCommand")
}

/// ```typescript
/// isStringScalar(value: unknown): value is Scalar<string>
/// ```
pub fn is_string_scalar(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isStringScalar")
}

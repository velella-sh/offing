//! Scaffold for `src/detectors/shell/parse-workflow.ts`.

const SOURCE: &str = "src/detectors/shell/parse-workflow.ts";

/// ```typescript
/// parseWorkflow(contents: string): WorkflowDeclaration[]
/// ```
pub fn parse_workflow(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWorkflow")
}

/// ```typescript
/// callback_54_30(a, b)
/// ```
pub fn parse_workflow_callback_54_30(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_30")
}

/// ```typescript
/// containsAlias(document: ReturnType<typeof parseDocument>): boolean
/// ```
pub fn contains_alias(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "containsAlias")
}

/// ```typescript
/// Alias()
/// ```
pub fn contains_alias_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// readLiteral(node: unknown, lineCounter: LineCounter): { value: string; line: number } | undefined
/// ```
pub fn read_literal(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readLiteral")
}

/// ```typescript
/// readShell(defaults: unknown, lineCounter: LineCounter, out: WorkflowDeclaration[]): void
/// ```
pub fn read_shell(
    _defaults_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _out_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readShell")
}

/// ```typescript
/// pushShell(node: unknown, lineCounter: LineCounter, out: WorkflowDeclaration[]): void
/// ```
pub fn push_shell(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _out_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pushShell")
}

/// ```typescript
/// readImage(node: unknown, lineCounter: LineCounter, out: WorkflowDeclaration[]): void
/// ```
pub fn read_image(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _out_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readImage")
}

/// ```typescript
/// pinnedImageProduct(registry: string, repository: string): "powershell" | "bash" | undefined
/// ```
pub fn pinned_image_product(
    _registry_1: &str,
    _repository_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pinnedImageProduct")
}

/// ```typescript
/// readJob(job: unknown, lineCounter: LineCounter, out: WorkflowDeclaration[]): void
/// ```
pub fn read_job(
    _job_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _out_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readJob")
}

/// ```typescript
/// readSteps(steps: unknown, lineCounter: LineCounter, out: WorkflowDeclaration[]): void
/// ```
pub fn read_steps(
    _steps_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _out_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readSteps")
}

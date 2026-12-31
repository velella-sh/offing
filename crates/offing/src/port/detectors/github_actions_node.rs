//! Scaffold for `src/detectors/github-actions-node.ts`.

const SOURCE: &str = "src/detectors/github-actions-node.ts";

/// ```typescript
/// child(node: unknown, key: string): unknown
/// ```
pub fn child(_node_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// setupRuntimeInput(step: unknown, input: SetupInput): Scalar | undefined
/// ```
pub fn setup_runtime_input(
    _step_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "setupRuntimeInput")
}

/// ```typescript
/// matrixList(job: YAMLMap, version: Scalar): YAMLSeq | undefined
/// ```
pub fn matrix_list(
    _job_1: &serde_json::Value,
    _version_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matrixList")
}

/// ```typescript
/// jobMatrix(job: YAMLMap): YAMLMap | undefined
/// ```
pub fn job_matrix(_job_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "jobMatrix")
}

/// ```typescript
/// hasAnchors(document: Document): boolean
/// ```
pub fn has_anchors(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasAnchors")
}

/// ```typescript
/// Alias()
/// ```
pub fn has_anchors_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// Node(_key, node)
/// ```
pub fn has_anchors_node(
    _key_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Node")
}

/// ```typescript
/// setupRuntimeInputs(contents: string, runtime: SetupRuntime | SetupInput): { lines: LineCounter; inputs: WorkflowInput[]; anchored: boolean }
/// ```
pub fn setup_runtime_inputs(
    _contents_1: &str,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setupRuntimeInputs")
}

/// ```typescript
/// setupRuntimeVersions(contents: string, runtime: SetupRuntime | SetupInput): SetupNodeVersion[]
/// ```
pub fn setup_runtime_versions(
    _contents_1: &str,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupRuntimeVersions")
}

/// ```typescript
/// callback_129_63({ version, scope })
/// ```
pub fn setup_runtime_versions_callback_129_63(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_63")
}

/// ```typescript
/// setupNodeVersions(contents: string): SetupNodeVersion[]
/// ```
pub fn setup_node_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupNodeVersions")
}

/// ```typescript
/// classifyNodeVersion(value: string): NodeVersionClass
/// ```
pub fn classify_node_version(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyNodeVersion")
}

/// ```typescript
/// open(part: string | undefined): boolean
/// ```
pub fn classify_node_version_open(_part_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "open")
}

//! Scaffold for `src/upgrade-completeness/runtimes.ts`.

const SOURCE: &str = "src/upgrade-completeness/runtimes.ts";

/// ```typescript
/// literal(value: string): string | undefined
/// ```
pub fn literal(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// callback_18_10(part)
/// ```
pub fn literal_callback_18_10(_part_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_10")
}

/// ```typescript
/// runtimeRef(value: string): Pick<UpgradeOccurrence, "declared" | "effective" | "unresolved">
/// ```
pub fn runtime_ref(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeRef")
}

/// ```typescript
/// workflowWorkspace(value: unknown): string | undefined
/// ```
pub fn workflow_workspace(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "workflowWorkspace")
}

/// ```typescript
/// defaultDirectory(map: YAMLMap): unknown
/// ```
pub fn default_directory(_map_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defaultDirectory")
}

/// ```typescript
/// sourceStep(step: unknown, version: Scalar): step is YAMLMap
/// ```
pub fn source_step(
    _step_1: &serde_json::Value,
    _version_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sourceStep")
}

/// ```typescript
/// setupSlot(document: Document, version: Scalar)
/// ```
pub fn setup_slot(
    _document_1: &serde_json::Value,
    _version_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setupSlot")
}

/// ```typescript
/// callback_52_35(candidate)
/// ```
pub fn setup_slot_callback_52_35(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_35")
}

/// ```typescript
/// workflowRuntimeInputs(file: WorkflowSnapshot, runtime: Runtime)
/// ```
pub fn workflow_runtime_inputs(
    _file_1: &serde_json::Value,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflowRuntimeInputs")
}

/// ```typescript
/// callback_72_68({ version, scope })
/// ```
pub fn workflow_runtime_inputs_callback_72_68(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_68")
}

/// ```typescript
/// workflowRuntimeOccurrences(file: WorkflowSnapshot, runtime: Runtime): UpgradeOccurrence[]
/// ```
pub fn workflow_runtime_occurrences(
    _file_1: &serde_json::Value,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowRuntimeOccurrences")
}

/// ```typescript
/// callback_81_55({ owner, values })
/// ```
pub fn workflow_runtime_occurrences_callback_81_55(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_55")
}

/// ```typescript
/// callback_82_41(value)
/// ```
pub fn workflow_runtime_occurrences_callback_81_55_callback_82_41(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_41")
}

/// ```typescript
/// callback_82_75(value)
/// ```
pub fn workflow_runtime_occurrences_callback_81_55_callback_82_75(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_75")
}

/// ```typescript
/// callback_83_23({ value, line, expression })
/// ```
pub fn workflow_runtime_occurrences_callback_81_55_callback_83_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_23")
}

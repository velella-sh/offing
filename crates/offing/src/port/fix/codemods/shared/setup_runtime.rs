//! Scaffold for `src/fix/codemods/shared/setup-runtime.ts`.

const SOURCE: &str = "src/fix/codemods/shared/setup-runtime.ts";

/// ```typescript
/// status(runtime: SetupRuntime, rules: readonly RegistryV2Rule[], value: string): VersionStatus
/// ```
pub fn status(
    _runtime_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _value_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "status")
}

/// ```typescript
/// callback_28_45(rule)
/// ```
pub fn status_callback_28_45(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_45")
}

/// ```typescript
/// callback_34_23(rule)
/// ```
pub fn status_callback_34_23(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_23")
}

/// ```typescript
/// isSetupRuntimeFinding(finding: Finding): boolean
/// ```
pub fn is_setup_runtime_finding(_finding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSetupRuntimeFinding")
}

/// ```typescript
/// setupRuntimePlanner(result: ScanResult)
/// ```
pub fn setup_runtime_planner(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setupRuntimePlanner")
}

/// ```typescript
/// linesFor(runtime: SetupRuntime): Promise<RuntimeLine[]>
/// ```
pub fn setup_runtime_planner_lines_for(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "linesFor")
}

/// ```typescript
/// callback_53_54(schedule)
/// ```
pub fn setup_runtime_planner_lines_for_callback_53_54(
    _schedule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_54")
}

/// ```typescript
/// rulesFor(runtime: SetupRuntime): Promise<RegistryV2Rule[]>
/// ```
pub fn setup_runtime_planner_rules_for(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rulesFor")
}

/// ```typescript
/// callback_61_43(document)
/// ```
pub fn setup_runtime_planner_rules_for_callback_61_43(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_43")
}

/// ```typescript
/// callback_63_9(rule)
/// ```
pub fn setup_runtime_planner_rules_for_callback_61_43_callback_63_9(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_9")
}

/// ```typescript
/// plan(contents: string, findings: readonly Finding[], refuse: Refuse | undefined): Promise<Edit[]>
/// ```
pub fn setup_runtime_planner_plan(
    _contents_1: &str,
    _findings_2: &[crate::types::Finding],
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_77_40(item)
/// ```
pub fn setup_runtime_planner_plan_callback_77_40(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_40")
}

/// ```typescript
/// state(value: string)
/// ```
pub fn setup_runtime_planner_plan_state(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "state")
}

/// ```typescript
/// planRuntime(contents: string, runtime: SetupRuntime, findings: readonly Finding[], day: string, state: (value: string) => VersionStatus, target: ReturnType<typeof runtimeTarget>, refuse: Refuse | undefined, scheduleLines: readonly RuntimeLine[]): Promise<Edit[]>
/// ```
#[allow(clippy::too_many_arguments)]
pub fn plan_runtime(
    _contents_1: &str,
    _runtime_2: &serde_json::Value,
    _findings_3: &[crate::types::Finding],
    _day_4: &str,
    _state_5: &serde_json::Value,
    _target_6: &serde_json::Value,
    _refuse_7: Option<&serde_json::Value>,
    _schedule_lines_8: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "planRuntime")
}

/// ```typescript
/// findingsAt(nodes: readonly unknown[], findings: readonly Finding[], lines: ReturnType<typeof setupRuntimeInputs>["lines"], state: (value: string) => VersionStatus): Finding[]
/// ```
pub fn findings_at(
    _nodes_1: &[serde_json::Value],
    _findings_2: &[crate::types::Finding],
    _lines_3: &serde_json::Value,
    _state_4: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "findingsAt")
}

/// ```typescript
/// callback_133_26({ location })
/// ```
pub fn findings_at_callback_133_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_26")
}

/// ```typescript
/// literalNode(node: unknown): node is Scalar & { range: NonNullable<Scalar["range"]> }
/// ```
pub fn literal_node(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "literalNode")
}

/// ```typescript
/// matrixEdit(contents: string, list: YAMLSeq, day: string, state: (value: string) => VersionStatus, restrictions: boolean, lines: readonly RuntimeLine[]): Edit | string
/// ```
pub fn matrix_edit(
    _contents_1: &str,
    _list_2: &serde_json::Value,
    _day_3: &str,
    _state_4: &serde_json::Value,
    _restrictions_5: bool,
    _lines_6: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matrixEdit")
}

/// ```typescript
/// callback_159_39(node)
/// ```
pub fn matrix_edit_callback_159_39(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_39")
}

/// ```typescript
/// callback_160_23(node)
/// ```
pub fn matrix_edit_callback_160_23(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_23")
}

/// ```typescript
/// callback_165_36(node)
/// ```
pub fn matrix_edit_callback_165_36(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_36")
}

/// ```typescript
/// supported(lines: readonly RuntimeLine[], version: string | undefined, day: string): boolean
/// ```
pub fn supported(
    _lines_1: &[serde_json::Value],
    _version_2: Option<&str>,
    _day_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "supported")
}

/// ```typescript
/// callback_171_27(item)
/// ```
pub fn supported_callback_171_27(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_27")
}

/// ```typescript
/// scalarEdit(contents: string, runtime: SetupRuntime, node: Scalar, target: ReturnType<typeof runtimeTarget>): Promise<Edit | string>
/// ```
pub fn scalar_edit(
    _contents_1: &str,
    _runtime_2: &serde_json::Value,
    _node_3: &serde_json::Value,
    _target_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scalarEdit")
}

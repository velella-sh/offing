//! Scaffold for `src/fleet/rollout/topology.ts`.

const SOURCE: &str = "src/fleet/rollout/topology.ts";

/// ```typescript
/// child(value: unknown, key: string): unknown
/// ```
pub fn child(_value_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// strings(value: unknown, defaults: boolean): Inputs
/// ```
pub fn strings(
    _value_1: &serde_json::Value,
    _defaults_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "strings")
}

/// ```typescript
/// use(value: unknown): NodeUse[]
/// ```
pub fn ts_use(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "use")
}

/// ```typescript
/// events(value: unknown): string[]
/// ```
pub fn events(_value_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "events")
}

/// ```typescript
/// callback_68_50({ key })
/// ```
pub fn events_callback_68_50(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_50")
}

/// ```typescript
/// callback_69_26(entry)
/// ```
pub fn events_callback_69_26(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_26")
}

/// ```typescript
/// parseRolloutWorkflow(source: string): Workflow | null
/// ```
pub fn parse_rollout_workflow(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseRolloutWorkflow")
}

/// ```typescript
/// Alias()
/// ```
pub fn parse_rollout_workflow_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// callback_88_31(trigger)
/// ```
pub fn parse_rollout_workflow_callback_88_31(
    _trigger_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_31")
}

/// ```typescript
/// callback_91_33({ value })
/// ```
pub fn parse_rollout_workflow_callback_91_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_33")
}

/// ```typescript
/// callback_95_31({ value })
/// ```
pub fn parse_rollout_workflow_callback_95_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_31")
}

/// ```typescript
/// target(ref: string, source: WorkflowLocation): CallLocation | undefined
/// ```
pub fn target(
    _ts_ref_1: &str,
    _source_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "target")
}

/// ```typescript
/// resolveInputs(values: Inputs, inherited: Inputs): Inputs
/// ```
pub fn resolve_inputs(
    _values_1: &serde_json::Value,
    _inherited_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveInputs")
}

/// ```typescript
/// callback_111_21([key, value])
/// ```
pub fn resolve_inputs_callback_111_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_21")
}

/// ```typescript
/// recordInstallations(workflow: Workflow, source: CallLocation, inputs: Inputs, via: readonly CallLocation[])
/// ```
pub fn record_installations(
    _workflow_1: &serde_json::Value,
    _source_2: &serde_json::Value,
    _inputs_3: &serde_json::Value,
    _via_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recordInstallations")
}

/// ```typescript
/// callback_119_35(step): Installation[]
/// ```
pub fn record_installations_callback_119_35(
    _step_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_119_35")
}

/// ```typescript
/// callback_123_54([key])
/// ```
pub fn record_installations_callback_119_35_callback_123_54(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_54")
}

/// ```typescript
/// callback_123_81(policyKey)
/// ```
pub fn record_installations_callback_119_35_callback_123_54_callback_123_81(
    _policy_key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_81")
}

/// ```typescript
/// callback_131_48({ reference })
/// ```
pub fn record_installations_callback_119_35_callback_131_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_48")
}

/// ```typescript
/// workflowKey({ repository, commit, path }: WorkflowLocation): string
/// ```
pub fn workflow_key(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "workflowKey")
}

/// ```typescript
/// pinnedTarget(call: NodeUse, source: CallLocation, { resolveRef }: TopologyReader, topology: Topology): Promise<CallLocation | undefined>
/// ```
pub fn pinned_target(
    _call_1: &serde_json::Value,
    _source_2: &serde_json::Value,
    _binding_3: &serde_json::Value,
    _topology_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pinnedTarget")
}

/// ```typescript
/// follow(call: NodeUse, source: CallLocation, inputs: Inputs, via: readonly CallLocation[], reader: TopologyReader, maxDepth: number, topology: Topology): Promise<void>
/// ```
pub fn follow(
    _call_1: &serde_json::Value,
    _source_2: &serde_json::Value,
    _inputs_3: &serde_json::Value,
    _via_4: &[serde_json::Value],
    _reader_5: &serde_json::Value,
    _max_depth_6: f64,
    _topology_7: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "follow")
}

/// ```typescript
/// callback_188_18(entry)
/// ```
pub fn follow_callback_188_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_188_18")
}

/// ```typescript
/// trace(workflow: Workflow, location: CallLocation, values: Inputs, via: readonly CallLocation[], reader: TopologyReader, maxDepth: number, topology: Topology): Promise<void>
/// ```
pub fn trace(
    _workflow_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _values_3: &serde_json::Value,
    _via_4: &[serde_json::Value],
    _reader_5: &serde_json::Value,
    _max_depth_6: f64,
    _topology_7: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "trace")
}

/// ```typescript
/// resolveTopology(root: Omit<WorkflowLocation, "path">, tree: WorkflowTree, reader: TopologyReader, maxDepth: number): Promise<Topology>
/// ```
pub fn resolve_topology(
    _root_1: &serde_json::Value,
    _tree_2: &serde_json::Value,
    _reader_3: &serde_json::Value,
    _max_depth_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveTopology")
}

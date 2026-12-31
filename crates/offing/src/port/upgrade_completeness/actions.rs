//! Scaffold for `src/upgrade-completeness/actions.ts`.

const SOURCE: &str = "src/upgrade-completeness/actions.ts";

/// ```typescript
/// readUse(context: WorkflowContext, node: YAMLMap, job: string, step: string): UpgradeOccurrence[]
/// ```
pub fn read_use(
    _context_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _job_3: &str,
    _step_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readUse")
}

/// ```typescript
/// stepKey(step: YAMLMap): string
/// ```
pub fn step_key(_step_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stepKey")
}

/// ```typescript
/// actionOccurrences(file: WorkflowSnapshot): UpgradeOccurrence[]
/// ```
pub fn action_occurrences(
    _file_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "actionOccurrences")
}

/// ```typescript
/// callback_66_65(ref)
/// ```
pub fn action_occurrences_callback_66_65(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_65")
}

/// ```typescript
/// callback_68_48({ key, value })
/// ```
pub fn action_occurrences_callback_68_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_48")
}

/// ```typescript
/// callback_75_31(step)
/// ```
pub fn action_occurrences_callback_68_48_callback_75_31(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_31")
}

/// ```typescript
/// workflowSnapshot(root: string): Promise<WorkflowSnapshot[]>
/// ```
pub fn workflow_snapshot(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowSnapshot")
}

/// ```typescript
/// callback_84_54(error: NodeJS.ErrnoException)
/// ```
pub fn workflow_snapshot_callback_84_54(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_54")
}

/// ```typescript
/// callback_91_45(file)
/// ```
pub fn workflow_snapshot_callback_91_45(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_45")
}

/// ```typescript
/// callback_92_34(_, index)
/// ```
pub fn workflow_snapshot_callback_92_34(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_34")
}

/// ```typescript
/// callback_94_26(file)
/// ```
pub fn workflow_snapshot_callback_94_26(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_26")
}

/// ```typescript
/// localActionCalls(file: WorkflowSnapshot, available: ReadonlySet<string>)
/// ```
pub fn local_action_calls(
    _file_1: &serde_json::Value,
    _available_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localActionCalls")
}

/// ```typescript
/// callback_104_48({ value })
/// ```
pub fn local_action_calls_callback_104_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_48")
}

/// ```typescript
/// callback_108_38(step)
/// ```
pub fn local_action_calls_callback_104_48_callback_108_38(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_38")
}

/// ```typescript
/// localCall(step: unknown, available: ReadonlySet<string>): { path: string; ref: string }[]
/// ```
pub fn local_call(
    _step_1: &serde_json::Value,
    _available_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "localCall")
}

/// ```typescript
/// callback_118_41(file)
/// ```
pub fn local_call_callback_118_41(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_41")
}

/// ```typescript
/// callback_119_32(candidate)
/// ```
pub fn local_call_callback_119_32(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_32")
}

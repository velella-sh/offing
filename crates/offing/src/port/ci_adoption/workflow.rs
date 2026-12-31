//! Scaffold for `src/ci-adoption/workflow.ts`.

const SOURCE: &str = "src/ci-adoption/workflow.ts";

/// ```typescript
/// digest(body: string): string
/// ```
pub fn digest(_body_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// intactManagedWorkflow(source: string): boolean
/// ```
pub fn intact_managed_workflow(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "intactManagedWorkflow")
}

/// ```typescript
/// sharedWorkflowRef({ repository, commit, path }: SharedWorkflow): string
/// ```
pub fn shared_workflow_ref(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sharedWorkflowRef")
}

/// ```typescript
/// inputsFor(level: InstallationMode)
/// ```
pub fn inputs_for(_level_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inputsFor")
}

/// ```typescript
/// offingStep(level: InstallationMode, scope: Record<string, unknown>): string
/// ```
pub fn offing_step(
    _level_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "offingStep")
}

/// ```typescript
/// renderInstallation(level: InstallationMode, scope: { baseline?: string; paths?: string; path?: string } = {}, template?: SharedWorkflow, mergeQueue = false): string
/// ```
pub fn render_installation(
    _level_1: &serde_json::Value,
    _scope_2: Option<&serde_json::Value>,
    _template_3: Option<&serde_json::Value>,
    _merge_queue_4: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderInstallation")
}

/// ```typescript
/// managedMergeQueue(source: string): boolean
/// ```
pub fn managed_merge_queue(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "managedMergeQueue")
}

/// ```typescript
/// callback_79_45(event)
/// ```
pub fn managed_merge_queue_callback_79_45(
    _event_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_45")
}

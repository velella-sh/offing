//! Scaffold for `src/ci-adoption/index.ts`.

const SOURCE: &str = "src/ci-adoption/index.ts";

/// ```typescript
/// retainedInputs(managed: string | null)
/// ```
pub fn retained_inputs(_managed_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "retainedInputs")
}

/// ```typescript
/// callback_15_61(action)
/// ```
pub fn retained_inputs_callback_15_61(
    _action_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_61")
}

/// ```typescript
/// managedMode(source: string): InstallationMode | undefined
/// ```
pub fn managed_mode(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "managedMode")
}

/// ```typescript
/// scopeFor(root: string, mode: InstallationChoice, prior: string | null)
/// ```
pub fn scope_for(
    _root_1: &str,
    _mode_2: &serde_json::Value,
    _prior_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scopeFor")
}

/// ```typescript
/// findManagedSteps(root: string)
/// ```
pub fn find_managed_steps(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findManagedSteps")
}

/// ```typescript
/// callback_48_65(step)
/// ```
pub fn find_managed_steps_callback_48_65(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_65")
}

/// ```typescript
/// planStep(root: string, mode: InstallationChoice, path: string, source: string, at: string | ManagedStep): Promise<InstallationPlan>
/// ```
pub fn plan_step(
    _root_1: &str,
    _mode_2: &serde_json::Value,
    _path_3: &str,
    _source_4: &str,
    _at_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planStep")
}

/// ```typescript
/// planJob(root: string, mode: InstallationChoice, target?: JobTarget)
/// ```
pub fn plan_job(
    _root_1: &str,
    _mode_2: &serde_json::Value,
    _target_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planJob")
}

/// ```typescript
/// planInstallation(root: string, mode: InstallationChoice, options: InstallOptions = {}): Promise<InstallationPlan>
/// ```
pub fn plan_installation(
    _root_1: &str,
    _mode_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planInstallation")
}

/// ```typescript
/// planStandalone(root: string, mode: InstallationMode, before: string | null, options: InstallOptions): Promise<InstallationPlan>
/// ```
pub fn plan_standalone(
    _root_1: &str,
    _mode_2: &serde_json::Value,
    _before_3: Option<&str>,
    _options_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planStandalone")
}

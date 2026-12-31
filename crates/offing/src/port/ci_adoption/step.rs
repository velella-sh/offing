//! Scaffold for `src/ci-adoption/step.ts`.

const SOURCE: &str = "src/ci-adoption/step.ts";

/// ```typescript
/// callback_13_57(all)
/// ```
pub fn callback_13_57(_all_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_57")
}

/// ```typescript
/// callback_13_91(v)
/// ```
pub fn callback_13_57_callback_13_91(
    _v_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_91")
}

/// ```typescript
/// callback_21_33(value)
/// ```
pub fn callback_21_33(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_33")
}

/// ```typescript
/// jobTarget(value: string): JobTarget | undefined
/// ```
pub fn job_target(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "jobTarget")
}

/// ```typescript
/// managedSteps(source: string): ManagedStep[]
/// ```
pub fn managed_steps(_source_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "managedSteps")
}

/// ```typescript
/// callback_45_50(match)
/// ```
pub fn managed_steps_callback_45_50(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_50")
}

/// ```typescript
/// stepsOf(source: string, at: string | number)
/// ```
pub fn steps_of(
    _source_1: &str,
    _at_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stepsOf")
}

/// ```typescript
/// jobOf(source: string, id: string)
/// ```
pub fn job_of(_source_1: &str, _id_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "jobOf")
}

/// ```typescript
/// compatibility(source: string, id: string, mode: InstallationMode): { path?: string } | string
/// ```
pub fn compatibility(
    _source_1: &str,
    _id_2: &str,
    _mode_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compatibility")
}

/// ```typescript
/// callback_88_38(step)
/// ```
pub fn compatibility_callback_88_38(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_38")
}

/// ```typescript
/// block(indent: string, mode: InstallationMode, scope: Record<string, unknown>, eol: string): string
/// ```
pub fn block(
    _indent_1: &str,
    _mode_2: &serde_json::Value,
    _scope_3: &serde_json::Value,
    _eol_4: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "block")
}

/// ```typescript
/// insertionPoint(source: string, steps: YAMLSeq)
/// ```
pub fn insertion_point(
    _source_1: &str,
    _steps_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "insertionPoint")
}

/// ```typescript
/// editStep(root: string, source: string, at: string | ManagedStep, mode: InstallationMode | "remove"): Promise<string | { reason: string }>
/// ```
pub fn edit_step(
    _root_1: &str,
    _source_2: &str,
    _at_3: &serde_json::Value,
    _mode_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "editStep")
}

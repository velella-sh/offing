//! Scaffold for `src/migration-evidence-review/config.ts`.

const SOURCE: &str = "src/migration-evidence-review/config.ts";

/// ```typescript
/// workflowTriggers(root: YAMLMap): string[]
/// ```
pub fn workflow_triggers(_root_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "workflowTriggers")
}

/// ```typescript
/// callback_42_50({ key })
/// ```
pub fn workflow_triggers_callback_42_50(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_50")
}

/// ```typescript
/// callback_43_24(entry)
/// ```
pub fn workflow_triggers_callback_43_24(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_24")
}

/// ```typescript
/// filteredEvents(root: YAMLMap, triggers: readonly string[]): string[]
/// ```
pub fn filtered_events(
    _root_1: &serde_json::Value,
    _triggers_2: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "filteredEvents")
}

/// ```typescript
/// callback_49_26(trigger)
/// ```
pub fn filtered_events_callback_49_26(
    _trigger_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_26")
}

/// ```typescript
/// callback_52_94(key)
/// ```
pub fn filtered_events_callback_49_26_callback_52_94(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_94")
}

/// ```typescript
/// inheritedDirectory(map: YAMLMap): unknown
/// ```
pub fn inherited_directory(_map_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inheritedDirectory")
}

/// ```typescript
/// readStep(step: unknown, lines: LineCounter, directory: unknown): VerificationStep[]
/// ```
pub fn read_step(
    _step_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _directory_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readStep")
}

/// ```typescript
/// callback_69_38(source)
/// ```
pub fn read_step_callback_69_38(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_38")
}

/// ```typescript
/// condition(map: YAMLMap): boolean
/// ```
pub fn condition(_map_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "condition")
}

/// ```typescript
/// advisory(map: YAMLMap): boolean
/// ```
pub fn advisory(_map_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "advisory")
}

/// ```typescript
/// validationRuntime(command: string): "node" | "python"
/// ```
pub fn validation_runtime(_command_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "validationRuntime")
}

/// ```typescript
/// verificationJobs({ path, contents }: WorkflowSnapshot): VerificationJob[]
/// ```
pub fn verification_jobs(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "verificationJobs")
}

/// ```typescript
/// callback_106_35({ key, value })
/// ```
pub fn verification_jobs_callback_106_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_35")
}

/// ```typescript
/// callback_109_51(row)
/// ```
pub fn verification_jobs_callback_106_35_callback_109_51(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_51")
}

/// ```typescript
/// callback_112_17([left], [right])
/// ```
pub fn verification_jobs_callback_106_35_callback_109_51_callback_112_17(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_17")
}

/// ```typescript
/// callback_113_16([axis, entry])
/// ```
pub fn verification_jobs_callback_106_35_callback_109_51_callback_113_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_16")
}

/// ```typescript
/// callback_128_79(step)
/// ```
pub fn verification_jobs_callback_106_35_callback_128_79(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_79")
}

/// ```typescript
/// callback_130_49(row)
/// ```
pub fn verification_jobs_callback_106_35_callback_130_49(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_49")
}

/// ```typescript
/// callback_133_52(step)
/// ```
pub fn verification_jobs_callback_106_35_callback_133_52(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_52")
}

/// ```typescript
/// jobKey({ path, job }: Pick<VerificationJob, "path" | "job">): string
/// ```
pub fn job_key(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "jobKey")
}

/// ```typescript
/// stepChange(before: VerificationStep, after: VerificationStep[]): ConfigurationReason | undefined
/// ```
pub fn step_change(
    _before_1: &serde_json::Value,
    _after_2: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "stepChange")
}

/// ```typescript
/// callback_145_39(step)
/// ```
pub fn step_change_callback_145_39(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_39")
}

/// ```typescript
/// callback_146_42(step)
/// ```
pub fn step_change_callback_146_42(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_42")
}

/// ```typescript
/// compareVerificationJob(before: VerificationJob, after?: VerificationJob): ConfigurationChange[]
/// ```
pub fn compare_verification_job(
    _before_1: &serde_json::Value,
    _after_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "compareVerificationJob")
}

/// ```typescript
/// change(reason: ConfigurationReason, line = current.line): ConfigurationChange
/// ```
pub fn compare_verification_job_change(
    _reason_1: &serde_json::Value,
    _line_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "change")
}

/// ```typescript
/// callback_160_61(step)
/// ```
pub fn compare_verification_job_callback_160_61(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_61")
}

/// ```typescript
/// callback_162_28({ command, directory })
/// ```
pub fn compare_verification_job_callback_160_61_callback_162_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_28")
}

/// ```typescript
/// callback_171_7(trigger)
/// ```
pub fn compare_verification_job_callback_171_7(
    _trigger_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_7")
}

/// ```typescript
/// callback_179_32(row)
/// ```
pub fn compare_verification_job_callback_179_32(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_32")
}

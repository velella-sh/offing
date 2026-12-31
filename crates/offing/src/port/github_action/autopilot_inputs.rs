//! Scaffold for `src/github-action/autopilot-inputs.ts`.

const SOURCE: &str = "src/github-action/autopilot-inputs.ts";

/// ```typescript
/// autopilotWorkspace(env: NodeJS.ProcessEnv)
/// ```
pub fn autopilot_workspace(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "autopilotWorkspace")
}

/// ```typescript
/// integer(name: string, value: string | undefined): number | undefined
/// ```
pub fn integer(_name_1: &str, _value_2: Option<&str>) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "integer")
}

/// ```typescript
/// workflowWave(env: NodeJS.ProcessEnv): number
/// ```
pub fn workflow_wave(_env_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "workflowWave")
}

/// ```typescript
/// workflowDriver(env: NodeJS.ProcessEnv, key: string | undefined)
/// ```
pub fn workflow_driver(
    _env_1: &serde_json::Value,
    _key_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflowDriver")
}

/// ```typescript
/// recordingFile(tree: string, recording: string): Promise<string>
/// ```
pub fn recording_file(_tree_1: &str, _recording_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "recordingFile")
}

/// ```typescript
/// callback_51_35()
/// ```
pub fn recording_file_callback_51_35() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_35")
}

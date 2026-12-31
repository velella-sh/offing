//! Scaffold for `src/github-action/autopilot-evidence.ts`.

const SOURCE: &str = "src/github-action/autopilot-evidence.ts";

/// ```typescript
/// autopilotEvidence(source: NodeJS.ProcessEnv, initialSecrets: readonly string[])
/// ```
pub fn autopilot_evidence(
    _source_1: &serde_json::Value,
    _initial_secrets_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "autopilotEvidence")
}

/// ```typescript
/// configure(secretEnv: readonly string[])
/// ```
pub fn autopilot_evidence_configure(
    _secret_env_1: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "configure")
}

/// ```typescript
/// capture(raw: string)
/// ```
pub fn autopilot_evidence_capture(_raw_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "capture")
}

/// ```typescript
/// publish(root: string, directory: string, run: AutopilotRun)
/// ```
pub fn autopilot_evidence_publish(
    _root_1: &str,
    _directory_2: &str,
    _run_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publish")
}

/// ```typescript
/// testEvidence(read: (name: string) => Promise<unknown>, verify: Proof["verify"], turn: number)
/// ```
pub fn test_evidence(
    _read_1: &serde_json::Value,
    _verify_2: &serde_json::Value,
    _turn_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "testEvidence")
}

/// ```typescript
/// callback_43_51()
/// ```
pub fn test_evidence_callback_43_51() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_51")
}

/// ```typescript
/// callback_47_46({ command }, commandIndex)
/// ```
pub fn test_evidence_callback_47_46(
    _binding_1: &serde_json::Value,
    _command_index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_46")
}

/// ```typescript
/// callback_49_7(run, index)
/// ```
pub fn test_evidence_callback_47_46_callback_49_7(
    _run_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_7")
}

/// ```typescript
/// terminalProof(root: string, directory: string, run: AutopilotRun, logs: ReadonlyMap<string, string>, source: NodeJS.ProcessEnv, names: readonly string[])
/// ```
pub fn terminal_proof(
    _root_1: &str,
    _directory_2: &str,
    _run_3: &serde_json::Value,
    _logs_4: &serde_json::Value,
    _source_5: &serde_json::Value,
    _names_6: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "terminalProof")
}

/// ```typescript
/// read(name: string)
/// ```
pub fn terminal_proof_read(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// callback_69_43(phase)
/// ```
pub fn terminal_proof_callback_69_43(
    _phase_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_43")
}

/// ```typescript
/// callback_71_38(_, index)
/// ```
pub fn terminal_proof_callback_71_38(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_38")
}

/// ```typescript
/// writeAutopilotArtifact(files: ReadonlyMap<string, string>, temporary?: string)
/// ```
pub fn write_autopilot_artifact(
    _files_1: &serde_json::Value,
    _temporary_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeAutopilotArtifact")
}

/// ```typescript
/// callback_88_20([name, bytes])
/// ```
pub fn write_autopilot_artifact_callback_88_20(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_20")
}

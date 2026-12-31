//! Scaffold for `src/proof/build.ts`.

const SOURCE: &str = "src/proof/build.ts";

/// ```typescript
/// recordedRange(input: unknown, verify: Proof["verify"])
/// ```
pub fn recorded_range(
    _input_1: &serde_json::Value,
    _verify_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recordedRange")
}

/// ```typescript
/// matchCommand(command: string, argv: readonly string[]): boolean
/// ```
pub fn match_command(_command_1: &str, _argv_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchCommand")
}

/// ```typescript
/// callback_50_17(arg)
/// ```
pub fn match_command_callback_50_17(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_17")
}

/// ```typescript
/// collectLogs(proof: Proof, source: ReadonlyMap<string, string>)
/// ```
pub fn collect_logs(
    _proof_1: &serde_json::Value,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectLogs")
}

/// ```typescript
/// add(sha256: string, text: string | undefined)
/// ```
pub fn collect_logs_add(
    _sha256_1: &str,
    _text_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// applyExecution(command: Proof["verify"]["commands"][number], testRun: Proof["testRuns"][number] | undefined, source: ReturnType<typeof collectLogs>): void
/// ```
pub fn apply_execution(
    _command_1: &serde_json::Value,
    _test_run_2: Option<&serde_json::Value>,
    _source_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyExecution")
}

/// ```typescript
/// commandLink(input: unknown): { commandIndex: number; testRunIndex: number | null }
/// ```
pub fn command_link(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commandLink")
}

/// ```typescript
/// verificationEvidence(proof: Proof, bindings: unknown, source: ReturnType<typeof collectLogs>): void
/// ```
pub fn verification_evidence(
    _proof_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
    _source_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "verificationEvidence")
}

/// ```typescript
/// callback_143_46({ status })
/// ```
pub fn verification_evidence_callback_143_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_46")
}

/// ```typescript
/// buildAutopilotProof(input: unknown, evidence: AutopilotProofEvidence, logs: ReadonlyMap<string, string>)
/// ```
pub fn build_autopilot_proof(
    _input_1: &serde_json::Value,
    _evidence_2: &serde_json::Value,
    _logs_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildAutopilotProof")
}

/// ```typescript
/// callback_170_40(phase)
/// ```
pub fn build_autopilot_proof_callback_170_40(
    _phase_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_40")
}

/// ```typescript
/// callback_172_58(phase)
/// ```
pub fn build_autopilot_proof_callback_172_58(
    _phase_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_58")
}

/// ```typescript
/// callback_179_71({ status })
/// ```
pub fn build_autopilot_proof_callback_179_71(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_71")
}

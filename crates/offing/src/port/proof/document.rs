//! Scaffold for `src/proof/document.ts`.

const SOURCE: &str = "src/proof/document.ts";

/// ```typescript
/// digest(bytes: Uint8Array | string): string
/// ```
pub fn digest(_bytes_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// logName(sha256: string): string
/// ```
pub fn log_name(_sha256_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "logName")
}

/// ```typescript
/// invalid(message: string): OffingError
/// ```
pub fn invalid(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invalid")
}

/// ```typescript
/// mismatch(message: string): OffingError
/// ```
pub fn mismatch(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mismatch")
}

/// ```typescript
/// loadValidator(): Promise<Ajv2020>
/// ```
pub fn load_validator() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadValidator")
}

/// ```typescript
/// validate<T>(stem: string, value: unknown): Promise<T>
/// ```
pub fn validate(
    _stem_1: &str,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validate")
}

/// ```typescript
/// checkedProof(value: unknown): Promise<Proof>
/// ```
pub fn checked_proof(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedProof")
}

/// ```typescript
/// checkedAutopilotRun(value: unknown): Promise<AutopilotRun>
/// ```
pub fn checked_autopilot_run(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedAutopilotRun")
}

/// ```typescript
/// checkedVerifyResult(value: unknown): Promise<VerifyResult>
/// ```
pub fn checked_verify_result(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedVerifyResult")
}

/// ```typescript
/// checkedTestRun(value: unknown): Promise<Proof["testRuns"][number]>
/// ```
pub fn checked_test_run(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedTestRun")
}

/// ```typescript
/// checkSummary({ range, verify }: Proof): void
/// ```
pub fn check_summary(_binding_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkSummary")
}

/// ```typescript
/// callback_78_81({ status })
/// ```
pub fn check_summary_callback_78_81(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_81")
}

/// ```typescript
/// validCommandEvidence({ status, exitCode, logSha256 }: VerifyResult["commands"][number]): boolean
/// ```
pub fn valid_command_evidence(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validCommandEvidence")
}

/// ```typescript
/// logEvidence(proof: Proof): Array<{ sha256: string; label: string }>
/// ```
pub fn log_evidence(_proof_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "logEvidence")
}

//! Scaffold for `src/attestation/check.ts`.

const SOURCE: &str = "src/attestation/check.ts";

/// ```typescript
/// bad(message: string): OffingError
/// ```
pub fn bad(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bad")
}

/// ```typescript
/// isRecord(input: unknown): input is Record<string, unknown>
/// ```
pub fn is_record(_input_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// loadValidator(): Promise<ValidateFunction<LifecycleStatement>>
/// ```
pub fn load_validator() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadValidator")
}

/// ```typescript
/// callback_48_7(url: string)
/// ```
pub fn load_validator_callback_48_7(_url_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_7")
}

/// ```typescript
/// strictJson(text: string): unknown
/// ```
pub fn strict_json(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "strictJson")
}

/// ```typescript
/// readAttestation(file: string): Promise<unknown>
/// ```
pub fn read_attestation(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readAttestation")
}

/// ```typescript
/// unwrap(input: unknown): { envelope: AttestationCheck["envelope"]; statement: unknown }
/// ```
pub fn unwrap(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unwrap")
}

/// ```typescript
/// project(statement: LifecycleStatement, asOf: string): AttestationCheck["components"]
/// ```
pub fn project(
    _statement_1: &serde_json::Value,
    _as_of_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "project")
}

/// ```typescript
/// callback_107_34({ rules, ...component })
/// ```
pub fn project_callback_107_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_34")
}

/// ```typescript
/// callback_109_33({ ruleId, date, daysLeftAtBuild })
/// ```
pub fn project_callback_107_34_callback_109_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_33")
}

/// ```typescript
/// callback_120_37(identity)
/// ```
pub fn project_callback_120_37(
    _identity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_37")
}

/// ```typescript
/// validateStatement(value: unknown): Promise<LifecycleStatement>
/// ```
pub fn validate_statement(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateStatement")
}

/// ```typescript
/// checkAttestationStatement(payload: unknown, asOf: string, subject?: string, envelope: AttestationCheck["envelope"] = "statement"): Promise<AttestationCheck>
/// ```
pub fn check_attestation_statement(
    _payload_1: &serde_json::Value,
    _as_of_2: &str,
    _subject_3: Option<&str>,
    _envelope_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkAttestationStatement")
}

/// ```typescript
/// callback_145_33(entry)
/// ```
pub fn check_attestation_statement_callback_145_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_33")
}

/// ```typescript
/// checkAttestation(file: string, asOf: string, subject?: string): Promise<AttestationCheck>
/// ```
pub fn check_attestation(
    _file_1: &str,
    _as_of_2: &str,
    _subject_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkAttestation")
}

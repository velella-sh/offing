//! Scaffold for `src/proof/publish.ts`.

const SOURCE: &str = "src/proof/publish.ts";

/// ```typescript
/// renderSummary(proof: Proof, recorded: boolean): string
/// ```
pub fn render_summary(
    _proof_1: &serde_json::Value,
    _recorded_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSummary")
}

/// ```typescript
/// callback_23_37(run)
/// ```
pub fn render_summary_callback_23_37(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_37")
}

/// ```typescript
/// callback_24_43({ attempts })
/// ```
pub fn render_summary_callback_24_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_43")
}

/// ```typescript
/// callback_25_38(status)
/// ```
pub fn render_summary_callback_25_38(
    _status_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_38")
}

/// ```typescript
/// callback_27_35(sum: bigint, value)
/// ```
pub fn render_summary_callback_27_35(
    _sum_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_35")
}

/// ```typescript
/// callback_28_32(value)
/// ```
pub fn render_summary_callback_28_32(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_32")
}

/// ```typescript
/// renderVerificationSummary(proof: Proof): string
/// ```
pub fn render_verification_summary(_proof_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderVerificationSummary")
}

/// ```typescript
/// renderBody(proof: Proof, json: string, recorded: boolean): string
/// ```
pub fn render_body(
    _proof_1: &serde_json::Value,
    _json_2: &str,
    _recorded_3: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBody")
}

/// ```typescript
/// omitTails(proof: Proof): void
/// ```
pub fn omit_tails(_proof_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "omitTails")
}

/// ```typescript
/// protectLogs(proof: Proof, source: ReadonlyMap<string, string>, redact: (text: string) => string, limit: number)
/// ```
pub fn protect_logs(
    _proof_1: &serde_json::Value,
    _source_2: &serde_json::Value,
    _redact_3: &serde_json::Value,
    _limit_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "protectLogs")
}

/// ```typescript
/// replaceDigests(proof: Proof, digests: ReadonlyMap<string, string>): void
/// ```
pub fn replace_digests(
    _proof_1: &serde_json::Value,
    _digests_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "replaceDigests")
}

/// ```typescript
/// prepareProofPublication(proof: Proof, logs: ReadonlyMap<string, string>, source: NodeJS.ProcessEnv, secretEnv: readonly string[]): Promise<{ body: string; files: ReadonlyMap<string, string> }>
/// ```
pub fn prepare_proof_publication(
    _proof_1: &serde_json::Value,
    _logs_2: &serde_json::Value,
    _source_3: &serde_json::Value,
    _secret_env_4: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareProofPublication")
}

/// ```typescript
/// prepareAutopilotProofPublication(run: unknown, evidence: AutopilotProofEvidence, logs: ReadonlyMap<string, string>, source: NodeJS.ProcessEnv, secretEnv: readonly string[]): Promise<{ body: string; files: ReadonlyMap<string, string> }>
/// ```
pub fn prepare_autopilot_proof_publication(
    _run_1: &serde_json::Value,
    _evidence_2: &serde_json::Value,
    _logs_3: &serde_json::Value,
    _source_4: &serde_json::Value,
    _secret_env_5: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareAutopilotProofPublication")
}

/// ```typescript
/// publish(proof: Proof, logs: ReadonlyMap<string, string>, source: NodeJS.ProcessEnv, secretEnv: readonly string[], recorded: boolean)
/// ```
pub fn publish(
    _proof_1: &serde_json::Value,
    _logs_2: &serde_json::Value,
    _source_3: &serde_json::Value,
    _secret_env_4: &[String],
    _recorded_5: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publish")
}

/// ```typescript
/// callback_140_5(_key, value: unknown)
/// ```
pub fn publish_callback_140_5(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_5")
}

/// ```typescript
/// callback_148_7(character)
/// ```
pub fn publish_callback_148_7(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_7")
}

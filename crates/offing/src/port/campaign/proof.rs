//! Scaffold for `src/campaign/proof.ts`.

const SOURCE: &str = "src/campaign/proof.ts";

/// ```typescript
/// saveCampaignProof(directory: string, row: CampaignRepository, files: ReadonlyMap<string, string>)
/// ```
pub fn save_campaign_proof(
    _directory_1: &str,
    _row_2: &serde_json::Value,
    _files_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "saveCampaignProof")
}

/// ```typescript
/// storedProof(row: CampaignRepository)
/// ```
pub fn stored_proof(_row_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "storedProof")
}

/// ```typescript
/// callback_28_79()
/// ```
pub fn stored_proof_callback_28_79() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_79")
}

/// ```typescript
/// passingProof(text: string, pin: string)
/// ```
pub fn passing_proof(_text_1: &str, _pin_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "passingProof")
}

/// ```typescript
/// callback_45_11()
/// ```
pub fn passing_proof_callback_45_11() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_11")
}

/// ```typescript
/// callback_46_12()
/// ```
pub fn passing_proof_callback_46_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_12")
}

/// ```typescript
/// callback_56_25({ attempts })
/// ```
pub fn passing_proof_callback_56_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_25")
}

/// ```typescript
/// validateLogs(proof: Awaited<ReturnType<typeof passingProof>>, files: ReadonlyMap<string, unknown>)
/// ```
pub fn validate_logs(
    _proof_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateLogs")
}

/// ```typescript
/// readCampaignProof(row: CampaignRepository, env: NodeJS.ProcessEnv)
/// ```
pub fn read_campaign_proof(
    _row_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCampaignProof")
}

/// ```typescript
/// callback_80_32(value)
/// ```
pub fn read_campaign_proof_callback_80_32(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_32")
}

/// ```typescript
/// callback_83_74(name)
/// ```
pub fn read_campaign_proof_callback_83_74(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_74")
}

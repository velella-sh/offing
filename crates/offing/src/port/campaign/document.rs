//! Scaffold for `src/campaign/document.ts`.

const SOURCE: &str = "src/campaign/document.ts";

/// ```typescript
/// invalidCampaign(message: string): OffingError
/// ```
pub fn invalid_campaign(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invalidCampaign")
}

/// ```typescript
/// isCanonicalTime(value: string): boolean
/// ```
pub fn is_canonical_time(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCanonicalTime")
}

/// ```typescript
/// validator<T>(file: string): Promise<ValidateFunction<T>>
/// ```
pub fn validator(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validator")
}

/// ```typescript
/// checked<T>(value: unknown, check: ValidateFunction<T>, label: string): T
/// ```
pub fn checked(
    _value_1: &serde_json::Value,
    _check_2: &serde_json::Value,
    _label_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checked")
}

/// ```typescript
/// readInput(file: string, yaml: boolean): Promise<unknown>
/// ```
pub fn read_input(_file_1: &str, _yaml_2: bool) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readInput")
}

/// ```typescript
/// checkBatching(batching: Batching): void
/// ```
pub fn check_batching(_batching_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkBatching")
}

/// ```typescript
/// checkHistory(repository: CampaignRepository): void
/// ```
pub fn check_history(_repository_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkHistory")
}

/// ```typescript
/// readCampaign(file: string): Promise<Campaign>
/// ```
pub fn read_campaign(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCampaign")
}

/// ```typescript
/// readCampaignState(file: string): Promise<CampaignState>
/// ```
pub fn read_campaign_state(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCampaignState")
}

/// ```typescript
/// readCampaignFleet(file: string): Promise<unknown>
/// ```
pub fn read_campaign_fleet(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCampaignFleet")
}

/// ```typescript
/// campaignBranch(id: string, { host, name }: CampaignRepository): string
/// ```
pub fn campaign_branch(_id_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "campaignBranch")
}

/// ```typescript
/// publicationUrl(row: CampaignRepository): string | undefined
/// ```
pub fn publication_url(_row_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "publicationUrl")
}

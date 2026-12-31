//! Scaffold for `src/campaign/publication.ts`.

const SOURCE: &str = "src/campaign/publication.ts";

/// ```typescript
/// draft(state: CampaignState, row: CampaignRepository, target: HostTarget, proof: Awaited<ReturnType<typeof readCampaignProof>>)
/// ```
pub fn draft(
    _state_1: &serde_json::Value,
    _row_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _proof_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "draft")
}

/// ```typescript
/// callback_34_5(character)
/// ```
pub fn draft_callback_34_5(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_5")
}

/// ```typescript
/// scope(row: CampaignRepository, target: HostTarget)
/// ```
pub fn scope(
    _row_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scope")
}

/// ```typescript
/// exactRequest(row: CampaignRepository, publication: CampaignPublication, number: number, forge: Forge, save: Save, now: () => number)
/// ```
pub fn exact_request(
    _row_1: &serde_json::Value,
    _publication_2: &serde_json::Value,
    _number_3: f64,
    _forge_4: &serde_json::Value,
    _save_5: &serde_json::Value,
    _now_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exactRequest")
}

/// ```typescript
/// requireCurrentPin(row: CampaignRepository, target: HostTarget, forge: Forge)
/// ```
pub fn require_current_pin(
    _row_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _forge_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requireCurrentPin")
}

/// ```typescript
/// validateDraft(previous: CampaignPublication | undefined, next: CampaignPublication, body: string, target: HostTarget)
/// ```
pub fn validate_draft(
    _previous_1: Option<&serde_json::Value>,
    _next_2: &serde_json::Value,
    _body_3: &str,
    _target_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateDraft")
}

/// ```typescript
/// ensureBranch(row: CampaignRepository, previous: CampaignPublication | undefined, publication: CampaignPublication, checkout: string, target: HostTarget, forge: Forge, save: Save, push = createCampaignBranch)
/// ```
#[allow(clippy::too_many_arguments)]
pub fn ensure_branch(
    _row_1: &serde_json::Value,
    _previous_2: Option<&serde_json::Value>,
    _publication_3: &serde_json::Value,
    _checkout_4: &str,
    _target_5: &serde_json::Value,
    _forge_6: &serde_json::Value,
    _save_7: &serde_json::Value,
    _push_8: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ensureBranch")
}

/// ```typescript
/// publishRow(state: CampaignState, row: CampaignRepository, target: HostTarget, save: Save, options: PublicationOptions, now: () => number)
/// ```
pub fn publish_row(
    _state_1: &serde_json::Value,
    _row_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _save_4: &serde_json::Value,
    _options_5: &serde_json::Value,
    _now_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishRow")
}

/// ```typescript
/// observe(row: CampaignRepository, target: HostTarget, save: Save, options: PublicationOptions, now: () => number, close: boolean)
/// ```
pub fn observe(
    _row_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _save_3: &serde_json::Value,
    _options_4: &serde_json::Value,
    _now_5: &serde_json::Value,
    _close_6: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "observe")
}

/// ```typescript
/// publishBatches(state: CampaignState, targets: ReturnType<typeof approvedTargets>, save: Save, oneBatch: boolean, options: PublicationOptions, now: () => number)
/// ```
pub fn publish_batches(
    _state_1: &serde_json::Value,
    _targets_2: &serde_json::Value,
    _save_3: &serde_json::Value,
    _one_batch_4: bool,
    _options_5: &serde_json::Value,
    _now_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishBatches")
}

/// ```typescript
/// managePublication(action: "publish" | "refresh" | "cancel", state: CampaignState, permissions: HostPermissions, save: Save, oneBatch: boolean, options: PublicationOptions = {}): Promise<string | undefined>
/// ```
pub fn manage_publication(
    _action_1: &str,
    _state_2: &serde_json::Value,
    _permissions_3: &serde_json::Value,
    _save_4: &serde_json::Value,
    _one_batch_5: bool,
    _options_6: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "managePublication")
}

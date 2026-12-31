//! Scaffold for `src/campaign-board/model.ts`.

const SOURCE: &str = "src/campaign-board/model.ts";

/// ```typescript
/// isComplete(status: CampaignRepository["status"]): boolean
/// ```
pub fn is_complete(_status_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComplete")
}

/// ```typescript
/// progress(rows: readonly CampaignRepository[])
/// ```
pub fn progress(_rows_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "progress")
}

/// ```typescript
/// callback_13_27({ status })
/// ```
pub fn progress_callback_13_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_27")
}

/// ```typescript
/// callback_14_25({ status })
/// ```
pub fn progress_callback_14_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_25")
}

/// ```typescript
/// callback_15_33({ status })
/// ```
pub fn progress_callback_15_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_33")
}

/// ```typescript
/// addToGroup<Key>(groups: Map<Key, CampaignRepository[]>, key: Key, repository: CampaignRepository): void
/// ```
pub fn add_to_group(
    _groups_1: &serde_json::Value,
    _key_2: &serde_json::Value,
    _repository_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addToGroup")
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// ownerProgress(repositories: readonly CampaignRepository[])
/// ```
pub fn owner_progress(
    _repositories_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ownerProgress")
}

/// ```typescript
/// callback_36_11([left], [right])
/// ```
pub fn owner_progress_callback_36_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_11")
}

/// ```typescript
/// callback_37_10([owner, rows])
/// ```
pub fn owner_progress_callback_37_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_10")
}

/// ```typescript
/// identifier(value: string): string
/// ```
pub fn identifier(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identifier")
}

/// ```typescript
/// batchActivity(rows: readonly CampaignRepository[])
/// ```
pub fn batch_activity(_rows_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "batchActivity")
}

/// ```typescript
/// callback_51_26([batch, repositories])
/// ```
pub fn batch_activity_callback_51_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_26")
}

/// ```typescript
/// callback_60_36({ status })
/// ```
pub fn batch_activity_callback_51_26_callback_60_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_36")
}

/// ```typescript
/// batchStatus(start: string | null, end: string | null): "completed" | "incomplete" | "queued"
/// ```
pub fn batch_status(_start_1: Option<&str>, _end_2: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "batchStatus")
}

/// ```typescript
/// projection(ends: readonly string[], remaining: number, observedAt: string)
/// ```
pub fn projection(
    _ends_1: &[String],
    _remaining_2: f64,
    _observed_at_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "projection")
}

/// ```typescript
/// campaignBoard(state: CampaignState)
/// ```
pub fn campaign_board(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "campaignBoard")
}

/// ```typescript
/// callback_92_38({ end })
/// ```
pub fn campaign_board_callback_92_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_38")
}

/// ```typescript
/// callback_99_28({ host, name, batch, owners, status, commit, deadline })
/// ```
pub fn campaign_board_callback_99_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_28")
}

/// ```typescript
/// callback_109_31({ start })
/// ```
pub fn campaign_board_callback_109_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_31")
}

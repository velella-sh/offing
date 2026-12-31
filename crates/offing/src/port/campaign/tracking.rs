//! Scaffold for `src/campaign/tracking.ts`.

const SOURCE: &str = "src/campaign/tracking.ts";

/// ```typescript
/// read<T>(schema: z.ZodType<T>, input: unknown): T
/// ```
pub fn read(
    _schema_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// render(state: CampaignState, marker: string)
/// ```
pub fn render(
    _state_1: &serde_json::Value,
    _marker_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "render")
}

/// ```typescript
/// callback_39_11([left], [right])
/// ```
pub fn render_callback_39_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_11")
}

/// ```typescript
/// callback_40_10([status, count])
/// ```
pub fn render_callback_40_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_10")
}

/// ```typescript
/// trackCampaign(state: CampaignState, scope: Awaited<ReturnType<typeof readOperationsPermission>>, options: HostHttpOptions & { env?: NodeJS.ProcessEnv } = {}): Promise<string>
/// ```
pub fn track_campaign(
    _state_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "trackCampaign")
}

/// ```typescript
/// callback_81_5(page)
/// ```
pub fn track_campaign_callback_81_5(
    _page_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_5")
}

/// ```typescript
/// callback_87_5(item)
/// ```
pub fn track_campaign_callback_87_5(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_5")
}

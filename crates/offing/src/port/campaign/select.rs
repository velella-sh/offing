//! Scaffold for `src/campaign/select.ts`.

const SOURCE: &str = "src/campaign/select.ts";

/// ```typescript
/// callback_44_11(value)
/// ```
pub fn callback_44_11(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_11")
}

/// ```typescript
/// callback_49_11(value)
/// ```
pub fn callback_49_11(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_11")
}

/// ```typescript
/// identity({ host, name }: Pick<FleetRow, "host" | "name">): string
/// ```
pub fn identity(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identity")
}

/// ```typescript
/// listed(repository: FleetRow, entries: readonly string[] = []): boolean
/// ```
pub fn listed(
    _repository_1: &serde_json::Value,
    _entries_2: Option<&[String]>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "listed")
}

/// ```typescript
/// matchesUpgrade(campaign: Campaign, row: FleetRow): Selection
/// ```
pub fn matches_upgrade(
    _campaign_1: &serde_json::Value,
    _row_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchesUpgrade")
}

/// ```typescript
/// callback_110_5(target)
/// ```
pub fn matches_upgrade_callback_110_5(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_5")
}

/// ```typescript
/// matchesRelease(campaign: Campaign, row: FleetRow): Selection
/// ```
pub fn matches_release(
    _campaign_1: &serde_json::Value,
    _row_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchesRelease")
}

/// ```typescript
/// callback_124_5(pin)
/// ```
pub fn matches_release_callback_124_5(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_5")
}

/// ```typescript
/// select(campaign: Campaign, row: FleetRow, findings: Observation[] | undefined): Selection
/// ```
pub fn select(
    _campaign_1: &serde_json::Value,
    _row_2: &serde_json::Value,
    _findings_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "select")
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// ownerDeadlines(repositories: readonly Planned[]): Map<string, string>
/// ```
pub fn owner_deadlines(
    _repositories_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ownerDeadlines")
}

/// ```typescript
/// ordered(repositories: readonly Planned[], size: number): CampaignRepository[]
/// ```
pub fn ordered(
    _repositories_1: &[serde_json::Value],
    _size_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "ordered")
}

/// ```typescript
/// callback_160_10({ findings, ...repository })
/// ```
pub fn ordered_callback_160_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_10")
}

/// ```typescript
/// callback_161_51(entry)
/// ```
pub fn ordered_callback_160_10_callback_161_51(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_51")
}

/// ```typescript
/// callback_162_41(entry)
/// ```
pub fn ordered_callback_160_10_callback_162_41(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_41")
}

/// ```typescript
/// callback_163_39(owner)
/// ```
pub fn ordered_callback_160_10_callback_163_39(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_39")
}

/// ```typescript
/// callback_167_7(a, b)
/// ```
pub fn ordered_callback_167_7(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_7")
}

/// ```typescript
/// callback_171_10({ repository, owners, deadline }, index)
/// ```
pub fn ordered_callback_171_10(
    _binding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_10")
}

/// ```typescript
/// observations(campaign: Campaign, row: FleetRow, forecastAsOf: string | undefined): Observation[] | undefined
/// ```
pub fn observations(
    _campaign_1: &serde_json::Value,
    _row_2: &serde_json::Value,
    _forecast_as_of_3: Option<&str>,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "observations")
}

/// ```typescript
/// callback_185_51({ ruleId })
/// ```
pub fn observations_callback_185_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_51")
}

/// ```typescript
/// stateMetadata(campaign: Campaign)
/// ```
pub fn state_metadata(_campaign_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stateMetadata")
}

/// ```typescript
/// planCampaign(campaign: Campaign, input: unknown): CampaignState
/// ```
pub fn plan_campaign(
    _campaign_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planCampaign")
}

/// ```typescript
/// callback_226_31(a, b)
/// ```
pub fn plan_campaign_callback_226_31(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_31")
}

/// ```typescript
/// exactVersion({ field, value }: RuntimePin): string | undefined
/// ```
pub fn exact_version(_binding_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "exactVersion")
}

/// ```typescript
/// captureCampaignEvidence(report: ScanResult, date: string): Promise<CampaignEvidence>
/// ```
pub fn capture_campaign_evidence(
    _report_1: &crate::types::ScanResult,
    _date_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "captureCampaignEvidence")
}

/// ```typescript
/// callback_259_33(pin)
/// ```
pub fn capture_campaign_evidence_callback_259_33(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_259_33")
}

/// ```typescript
/// callback_263_61(pin)
/// ```
pub fn capture_campaign_evidence_callback_263_61(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_263_61")
}

/// ```typescript
/// callback_270_47({ fixer })
/// ```
pub fn capture_campaign_evidence_callback_270_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_270_47")
}

/// ```typescript
/// callback_272_15({ command })
/// ```
pub fn capture_campaign_evidence_callback_272_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_15")
}

/// ```typescript
/// callback_272_46(argument)
/// ```
pub fn capture_campaign_evidence_callback_272_15_callback_272_46(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_46")
}

/// ```typescript
/// callback_273_12({ kind, command })
/// ```
pub fn capture_campaign_evidence_callback_273_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_12")
}

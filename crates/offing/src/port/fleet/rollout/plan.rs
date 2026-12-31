//! Scaffold for `src/fleet/rollout/plan.ts`.

const SOURCE: &str = "src/fleet/rollout/plan.ts";

/// ```typescript
/// validatePlan(options: PlanOptions): void
/// ```
pub fn validate_plan(_options_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validatePlan")
}

/// ```typescript
/// requestFor(row: InventoryRow, template?: ProposalRequest["template"]): ProposalRequest | undefined
/// ```
pub fn request_for(
    _row_1: &serde_json::Value,
    _template_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "requestFor")
}

/// ```typescript
/// prepare(request: ProposalRequest, propose: ProposeRepository): Promise<PlannedRepository>
/// ```
pub fn prepare(
    _request_1: &serde_json::Value,
    _propose_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepare")
}

/// ```typescript
/// callback_54_49()
/// ```
pub fn prepare_callback_54_49() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_49")
}

/// ```typescript
/// groupWaves(ready: readonly PlannedRepository[], { pilotSize, waveSize }: PlanOptions): RolloutWave[]
/// ```
pub fn group_waves(
    _ready_1: &[serde_json::Value],
    _binding_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "groupWaves")
}

/// ```typescript
/// planRollout(inventory: Inventory, options: PlanOptions, propose: ProposeRepository): Promise<{
///   proposals: PlannedRepository[];
///   unplanned: Inventory["repositories"];
///   waves: RolloutWave[];
///   stop: RolloutStopConditions;
/// }>
/// ```
pub fn plan_rollout(
    _inventory_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _propose_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planRollout")
}

/// ```typescript
/// callback_94_34({ proposal })
/// ```
pub fn plan_rollout_callback_94_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_34")
}

/// ```typescript
/// checkWave(wave: RolloutWave, heads: ReadonlyMap<string, string>, failures: readonly string[], { maxFailures }: RolloutStopConditions): WaveResult
/// ```
pub fn check_wave(
    _wave_1: &serde_json::Value,
    _heads_2: &serde_json::Value,
    _failures_3: &[String],
    _binding_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkWave")
}

/// ```typescript
/// callback_110_42({ repository, base })
/// ```
pub fn check_wave_callback_110_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_42")
}

/// ```typescript
/// callback_112_79({ repository })
/// ```
pub fn check_wave_callback_112_79(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_79")
}

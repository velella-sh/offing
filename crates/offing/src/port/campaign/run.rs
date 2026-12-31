//! Scaffold for `src/campaign/run.ts`.

const SOURCE: &str = "src/campaign/run.ts";

/// ```typescript
/// lockState(path: string)
/// ```
pub fn lock_state(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lockState")
}

/// ```typescript
/// callback_30_54()
/// ```
pub fn lock_state_callback_30_54() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_54")
}

/// ```typescript
/// saveState(file: string, content: string)
/// ```
pub fn save_state(_file_1: &str, _content_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "saveState")
}

/// ```typescript
/// updateCampaign<T>(file: string, use: (state: CampaignState, save: Save) => Promise<T>)
/// ```
pub fn update_campaign(
    _file_1: &str,
    _ts_use_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updateCampaign")
}

/// ```typescript
/// callback_58_29()
/// ```
pub fn update_campaign_callback_58_29() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_29")
}

/// ```typescript
/// callback_60_30()
/// ```
pub fn update_campaign_callback_58_29_callback_60_30() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_30")
}

/// ```typescript
/// readRunInputs(file: string): Promise<ReadonlyMap<string, LocalInput>>
/// ```
pub fn read_run_inputs(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRunInputs")
}

/// ```typescript
/// callback_80_87()
/// ```
pub fn read_run_inputs_callback_80_87() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_87")
}

/// ```typescript
/// result(state: string, reason?: string): CampaignResult
/// ```
pub fn result(_state_1: &str, _reason_2: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "result")
}

/// ```typescript
/// previousRun(repository: CampaignRepository, runId: string): Promise<CampaignResult>
/// ```
pub fn previous_run(
    _repository_1: &serde_json::Value,
    _run_id_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "previousRun")
}

/// ```typescript
/// callback_118_12()
/// ```
pub fn previous_run_callback_118_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_12")
}

/// ```typescript
/// callback_126_12()
/// ```
pub fn previous_run_callback_126_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_12")
}

/// ```typescript
/// localCampaign(state: CampaignState, inputs: ReadonlyMap<string, LocalInput>, backend: LocalRunBackend = {}): CampaignExecution
/// ```
pub fn local_campaign(
    _state_1: &serde_json::Value,
    _inputs_2: &serde_json::Value,
    _backend_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localCampaign")
}

/// ```typescript
/// execute(row, checkpoint)
/// ```
pub fn local_campaign_execute(
    _row_1: &serde_json::Value,
    _checkpoint_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "execute")
}

/// ```typescript
/// callback_150_56(tree, checkout)
/// ```
pub fn local_campaign_execute_callback_150_56(
    _tree_1: &serde_json::Value,
    _checkout_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_56")
}

/// ```typescript
/// configure(config)
/// ```
pub fn local_campaign_execute_callback_150_56_configure(
    _config_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "configure")
}

/// ```typescript
/// callback_176_94()
/// ```
pub fn local_campaign_execute_callback_150_56_callback_176_94()
-> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_94")
}

/// ```typescript
/// callback_179_14()
/// ```
pub fn local_campaign_execute_callback_179_14() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_14")
}

/// ```typescript
/// transition(row: CampaignRepository, status: RepositoryStatus, clock: Clock): void
/// ```
pub fn transition(
    _row_1: &serde_json::Value,
    _status_2: &serde_json::Value,
    _clock_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "transition")
}

/// ```typescript
/// active(row: CampaignRepository): boolean
/// ```
pub fn active(_row_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "active")
}

/// ```typescript
/// runRow(row: CampaignRepository, execution: CampaignExecution, save: Save, clock: Clock)
/// ```
pub fn run_row(
    _row_1: &serde_json::Value,
    _execution_2: &serde_json::Value,
    _save_3: &serde_json::Value,
    _clock_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runRow")
}

/// ```typescript
/// callback_202_48(run)
/// ```
pub fn run_row_callback_202_48(_run_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_48")
}

/// ```typescript
/// runBatch(rows: CampaignRepository[], concurrency: number, work: (row: CampaignRepository) => Promise<void>)
/// ```
pub fn run_batch(
    _rows_1: &[serde_json::Value],
    _concurrency_2: f64,
    _work_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runBatch")
}

/// ```typescript
/// callback_219_37(outcome)
/// ```
pub fn run_batch_callback_219_37(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_37")
}

/// ```typescript
/// gap(state: CampaignState, batch: number, now: number): string | undefined
/// ```
pub fn gap(
    _state_1: &serde_json::Value,
    _batch_2: f64,
    _now_3: f64,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "gap")
}

/// ```typescript
/// callback_225_46(row)
/// ```
pub fn gap_callback_225_46(_row_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_46")
}

/// ```typescript
/// evaluateBatch(state: CampaignState, number: number, rows: CampaignRepository[], save: Save)
/// ```
pub fn evaluate_batch(
    _state_1: &serde_json::Value,
    _number_2: f64,
    _rows_3: &[serde_json::Value],
    _save_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateBatch")
}

/// ```typescript
/// callback_237_30({ status })
/// ```
pub fn evaluate_batch_callback_237_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_237_30")
}

/// ```typescript
/// recoverUncheckedBatches(state: CampaignState, nextBatch: number, save: Save)
/// ```
pub fn recover_unchecked_batches(
    _state_1: &serde_json::Value,
    _next_batch_2: f64,
    _save_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recoverUncheckedBatches")
}

/// ```typescript
/// callback_251_44(row)
/// ```
pub fn recover_unchecked_batches_callback_251_44(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_44")
}

/// ```typescript
/// runCampaign(state: CampaignState, execution: CampaignExecution, save: Save, oneBatch: boolean, clock: Clock = Date.now): Promise<string>
/// ```
pub fn run_campaign(
    _state_1: &serde_json::Value,
    _execution_2: &serde_json::Value,
    _save_3: &serde_json::Value,
    _one_batch_4: bool,
    _clock_5: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runCampaign")
}

/// ```typescript
/// callback_275_44(row)
/// ```
pub fn run_campaign_callback_275_44(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_275_44")
}

/// ```typescript
/// callback_276_54(row)
/// ```
pub fn run_campaign_callback_276_54(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_276_54")
}

/// ```typescript
/// controlCampaign(state: CampaignState, action: "pause" | "resume" | "retry" | "cancel", repository?: string, clock: Clock = Date.now): void
/// ```
pub fn control_campaign(
    _state_1: &serde_json::Value,
    _action_2: &str,
    _repository_3: Option<&str>,
    _clock_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "controlCampaign")
}

/// ```typescript
/// retryCampaign(state: CampaignState, repository: string | undefined, clock: Clock): void
/// ```
pub fn retry_campaign(
    _state_1: &serde_json::Value,
    _repository_2: Option<&str>,
    _clock_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "retryCampaign")
}

/// ```typescript
/// callback_305_5(row)
/// ```
pub fn retry_campaign_callback_305_5(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_305_5")
}

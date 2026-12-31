//! Scaffold for `src/agent-drivers/replay.ts`.

const SOURCE: &str = "src/agent-drivers/replay.ts";

/// ```typescript
/// edits(value: unknown): Array<[string, string]>
/// ```
pub fn edits(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "edits")
}

/// ```typescript
/// callback_28_31([path])
/// ```
pub fn edits_callback_28_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_31")
}

/// ```typescript
/// callback_29_22([path, content])
/// ```
pub fn edits_callback_29_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_22")
}

/// ```typescript
/// inside(root: string, path: string): Promise<boolean>
/// ```
pub fn inside(_root_1: &str, _path_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "inside")
}

/// ```typescript
/// destinationMode(path: string): Promise<number | undefined>
/// ```
pub fn destination_mode(_path_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "destinationMode")
}

/// ```typescript
/// write(path: string, content: string | Uint8Array): Promise<void>
/// ```
pub fn write(_path_1: &str, _content_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// recordedUsage(value: unknown, count: number): BudgetUsage[]
/// ```
pub fn recorded_usage(
    _value_1: &serde_json::Value,
    _count_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "recordedUsage")
}

/// ```typescript
/// callback_79_65()
/// ```
pub fn recorded_usage_callback_79_65() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_65")
}

/// ```typescript
/// callback_81_20(item: unknown)
/// ```
pub fn recorded_usage_callback_81_20(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_20")
}

/// ```typescript
/// applyGuarded(root: string, turn: Array<[string, string]>, meter: { check: () => string | null; finish: () => string | null }): Promise<string | null>
/// ```
pub fn apply_guarded(
    _root_1: &str,
    _turn_2: &[serde_json::Value],
    _meter_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "applyGuarded")
}

/// ```typescript
/// new(readonly reason: string, message: string)
/// ```
pub fn replay_refusal_new(
    _reason_1: &str,
    _message_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// guardrails(options: ReplayGuardrails)
/// ```
pub fn guardrails(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "guardrails")
}

/// ```typescript
/// plan(file: string, input: AgentRunInput, guard?: ReturnType<typeof guardrails>)
/// ```
pub fn plan(
    _file_1: &str,
    _input_2: &serde_json::Value,
    _guard_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_165_43(turn)
/// ```
pub fn plan_callback_165_43(_turn_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_43")
}

/// ```typescript
/// callback_165_62([path])
/// ```
pub fn plan_callback_165_43_callback_165_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_62")
}

/// ```typescript
/// callback_169_16(turn)
/// ```
pub fn plan_callback_169_16(_turn_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_16")
}

/// ```typescript
/// callback_169_36([path, content])
/// ```
pub fn plan_callback_169_16_callback_169_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_36")
}

/// ```typescript
/// callback_179_35(turn, index)
/// ```
pub fn plan_callback_179_35(
    _turn_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_35")
}

/// ```typescript
/// rejectBudget(stop: string): never
/// ```
pub fn reject_budget(_stop_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rejectBudget")
}

/// ```typescript
/// applyReplayTurn(root: string, turn: Array<[string, string]>, usage: BudgetUsage, guard: ReturnType<typeof guardrails> | undefined, confirm?: (wallTimeMs: number) => Promise<void>): Promise<void>
/// ```
pub fn apply_replay_turn(
    _root_1: &str,
    _turn_2: &[serde_json::Value],
    _usage_3: &serde_json::Value,
    _guard_4: Option<&serde_json::Value>,
    _confirm_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyReplayTurn")
}

/// ```typescript
/// check()
/// ```
pub fn apply_replay_turn_check() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// finish()
/// ```
pub fn apply_replay_turn_finish() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// stageReplayWorker(staging: string): Promise<void>
/// ```
pub fn stage_replay_worker(_staging_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stageReplayWorker")
}

/// ```typescript
/// callback_217_89(error: unknown)
/// ```
pub fn stage_replay_worker_callback_217_89(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_217_89")
}

/// ```typescript
/// stageWorker(staging: string, turns: readonly PlannedTurn[], config: AutopilotConfig, remaining: number)
/// ```
pub fn stage_worker(
    _staging_1: &str,
    _turns_2: &[serde_json::Value],
    _config_3: &serde_json::Value,
    _remaining_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stageWorker")
}

/// ```typescript
/// callback_226_39({ turn })
/// ```
pub fn stage_worker_callback_226_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_39")
}

/// ```typescript
/// callback_226_62([path])
/// ```
pub fn stage_worker_callback_226_39_callback_226_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_62")
}

/// ```typescript
/// callback_234_24({ turn })
/// ```
pub fn stage_worker_callback_234_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_234_24")
}

/// ```typescript
/// callback_235_28({ usage })
/// ```
pub fn stage_worker_callback_235_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_28")
}

/// ```typescript
/// readReceipt(bytes: Buffer, turns: readonly PlannedTurn[]): ReplayReceipt
/// ```
pub fn read_receipt(
    _bytes_1: &serde_json::Value,
    _turns_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readReceipt")
}

/// ```typescript
/// callback_268_36([left], [right])
/// ```
pub fn read_receipt_callback_268_36(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_268_36")
}

/// ```typescript
/// replayInContainer(turns: readonly PlannedTurn[], options: ReplayGuardrails, connect?: ConnectDocker, turnWallTimeMs?: number): Promise<ReplayReceipt>
/// ```
pub fn replay_in_container(
    _turns_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
    _connect_3: Option<&serde_json::Value>,
    _turn_wall_time_ms_4: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replayInContainer")
}

/// ```typescript
/// remaining()
/// ```
pub fn replay_in_container_remaining() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remaining")
}

/// ```typescript
/// callback_295_45(args)
/// ```
pub fn replay_in_container_callback_295_45(
    _args_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_295_45")
}

/// ```typescript
/// stdout(chunk)
/// ```
pub fn replay_in_container_stdout(
    _chunk_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stdout")
}

/// ```typescript
/// stderr()
/// ```
pub fn replay_in_container_stderr() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stderr")
}

/// ```typescript
/// acceptedTurns(turns: PlannedTurn[], options?: ReplayGuardrails, connect?: ConnectDocker)
/// ```
pub fn accepted_turns(
    _turns_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
    _connect_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "acceptedTurns")
}

/// ```typescript
/// confirmContainerTurn(turn: PlannedTurn, options: ReplayGuardrails, connect: ConnectDocker | undefined, wallTimeMs: number): Promise<void>
/// ```
pub fn confirm_container_turn(
    _turn_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _connect_3: Option<&serde_json::Value>,
    _wall_time_ms_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "confirmContainerTurn")
}

/// ```typescript
/// replayTurns(data: Awaited<ReturnType<typeof plan>>, options: ReplayGuardrails | undefined, guard: ReturnType<typeof guardrails> | undefined, progress: { applied: Set<string>; completed: number }, container?: { connect: ConnectDocker | undefined }): Promise<void>
/// ```
pub fn replay_turns(
    _data_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
    _guard_3: Option<&serde_json::Value>,
    _progress_4: &serde_json::Value,
    _container_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "replayTurns")
}

/// ```typescript
/// callback_359_28([path])
/// ```
pub fn replay_turns_callback_359_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_359_28")
}

/// ```typescript
/// callback_364_11(wallTimeMs: number)
/// ```
pub fn replay_turns_callback_364_11(_wall_time_ms_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_364_11")
}

/// ```typescript
/// replayDriver(file: string, options: ReplayGuardrails | undefined, container?: { connect: ConnectDocker | undefined })
/// ```
pub fn replay_driver(
    _file_1: &str,
    _options_2: Option<&serde_json::Value>,
    _container_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replayDriver")
}

/// ```typescript
/// detect()
/// ```
pub fn replay_driver_detect() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// version()
/// ```
pub fn replay_driver_version() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "version")
}

/// ```typescript
/// run(input)
/// ```
pub fn replay_driver_run(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// createReplayDriver(file: string, options?: ReplayGuardrails)
/// ```
pub fn create_replay_driver(
    _file_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createReplayDriver")
}

/// ```typescript
/// createContainerReplayDriver(file: string, options: ReplayGuardrails, connect?: ConnectDocker)
/// ```
pub fn create_container_replay_driver(
    _file_1: &str,
    _options_2: &serde_json::Value,
    _connect_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createContainerReplayDriver")
}

/// ```typescript
/// readProposalFiles(tree: string, paths: readonly string[], containsSecret: (value: string) => boolean)
/// ```
pub fn read_proposal_files(
    _tree_1: &str,
    _paths_2: &[String],
    _contains_secret_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readProposalFiles")
}

/// ```typescript
/// callback_449_66()
/// ```
pub fn read_proposal_files_callback_449_66() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_449_66")
}

/// ```typescript
/// callback_451_7()
/// ```
pub fn read_proposal_files_callback_451_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_451_7")
}

/// ```typescript
/// proposalEntries(proposal: unknown): Array<[string, string]>
/// ```
pub fn proposal_entries(
    _proposal_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "proposalEntries")
}

/// ```typescript
/// callback_472_57(item: unknown)
/// ```
pub fn proposal_entries_callback_472_57(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_472_57")
}

/// ```typescript
/// callback_477_31([path])
/// ```
pub fn proposal_entries_callback_477_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_477_31")
}

/// ```typescript
/// applyAgentProposal(tree: string, proposal: unknown, permits: (path: string) => boolean, containsSecret: (value: string) => boolean, meter: Parameters<typeof applyGuarded>[2])
/// ```
pub fn apply_agent_proposal(
    _tree_1: &str,
    _proposal_2: &serde_json::Value,
    _permits_3: &serde_json::Value,
    _contains_secret_4: &serde_json::Value,
    _meter_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applyAgentProposal")
}

/// ```typescript
/// callback_496_73([path])
/// ```
pub fn apply_agent_proposal_callback_496_73(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_496_73")
}

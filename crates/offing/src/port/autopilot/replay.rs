//! Scaffold for `src/autopilot/replay.ts`.

const SOURCE: &str = "src/autopilot/replay.ts";

/// ```typescript
/// protectSelection(run: AutopilotRun, selection: Selection, redact: (text: string) => string): void
/// ```
pub fn protect_selection(
    _run_1: &serde_json::Value,
    _selection_2: &serde_json::Value,
    _redact_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "protectSelection")
}

/// ```typescript
/// prepareReplay(tree: string, file: string, run: AutopilotRun, started: number, { scan, selection }: Awaited<ReturnType<typeof planAutopilot>>)
/// ```
pub fn prepare_replay(
    _tree_1: &str,
    _file_2: &str,
    _run_3: &serde_json::Value,
    _started_4: f64,
    _binding_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareReplay")
}

/// ```typescript
/// callback_54_62(id)
/// ```
pub fn prepare_replay_callback_54_62(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_62")
}

/// ```typescript
/// stop(run: AutopilotRun, reason: string, report?: LoopOptions["report"]): false
/// ```
pub fn stop(
    _run_1: &serde_json::Value,
    _reason_2: &str,
    _report_3: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "stop")
}

/// ```typescript
/// baselinePlan(tree: string, run: AutopilotRun, options: LoopOptions): Promise<TestPlan | undefined>
/// ```
pub fn baseline_plan(
    _tree_1: &str,
    _run_2: &serde_json::Value,
    _options_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "baselinePlan")
}

/// ```typescript
/// compareWave(before: ScanResult, after: ScanResult, selected: ReadonlySet<string>)
/// ```
pub fn compare_wave(
    _before_1: &crate::types::ScanResult,
    _after_2: &crate::types::ScanResult,
    _selected_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareWave")
}

/// ```typescript
/// callback_105_43(finding)
/// ```
pub fn compare_wave_callback_105_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_43")
}

/// ```typescript
/// callback_110_38(finding)
/// ```
pub fn compare_wave_callback_110_38(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_38")
}

/// ```typescript
/// waveEvidence(before: ScanResult, after: ScanResult, selected: ReadonlySet<string>, tests: readonly ContainerTestResult[])
/// ```
pub fn wave_evidence(
    _before_1: &crate::types::ScanResult,
    _after_2: &crate::types::ScanResult,
    _selected_3: &serde_json::Value,
    _tests_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "waveEvidence")
}

/// ```typescript
/// callback_131_27({ command })
/// ```
pub fn wave_evidence_callback_131_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_27")
}

/// ```typescript
/// recordTests(test: TestPlan, checkout: AutopilotCheckout, deadline: number, redact: (value: string) => string): PhaseTests
/// ```
pub fn record_tests(
    _test_1: &serde_json::Value,
    _checkout_2: &serde_json::Value,
    _deadline_3: f64,
    _redact_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recordTests")
}

/// ```typescript
/// callback_147_10(name)
/// ```
pub fn record_tests_callback_147_10(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_10")
}

/// ```typescript
/// phase(session: ReplaySession, next: Parameters<typeof advanceRun>[1]): void
/// ```
pub fn phase(_session_1: &serde_json::Value, _next_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "phase")
}

/// ```typescript
/// progressId(checkout: AutopilotCheckout, tests: readonly ContainerTestResult[])
/// ```
pub fn progress_id(
    _checkout_1: &serde_json::Value,
    _tests_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "progressId")
}

/// ```typescript
/// callback_181_58({ name, file })
/// ```
pub fn progress_id_callback_181_58(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_181_58")
}

/// ```typescript
/// callback_182_30({ command, attempts })
/// ```
pub fn progress_id_callback_182_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_182_30")
}

/// ```typescript
/// updateVerification(session: ReplaySession, state: LoopState)
/// ```
pub fn update_verification(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updateVerification")
}

/// ```typescript
/// completed(session: ReplaySession, state: LoopState): boolean
/// ```
pub fn completed(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "completed")
}

/// ```typescript
/// verifyTerminal(session: ReplaySession, state: LoopState, reason?: string): Promise<boolean>
/// ```
pub fn verify_terminal(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
    _reason_3: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "verifyTerminal")
}

/// ```typescript
/// replayPhase(session: ReplaySession, state: LoopState): Promise<boolean>
/// ```
pub fn replay_phase(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "replayPhase")
}

/// ```typescript
/// packets()
/// ```
pub fn replay_phase_packets() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packets")
}

/// ```typescript
/// callback_225_62({ id })
/// ```
pub fn replay_phase_packets_callback_225_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_62")
}

/// ```typescript
/// callback_226_40(id)
/// ```
pub fn replay_phase_packets_callback_226_40(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_40")
}

/// ```typescript
/// beforeTurn(number)
/// ```
pub fn replay_phase_before_turn(
    _number_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "beforeTurn")
}

/// ```typescript
/// afterTurn(number, files, usage)
/// ```
pub fn replay_phase_after_turn(
    _number_1: &serde_json::Value,
    _files_2: &serde_json::Value,
    _usage_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "afterTurn")
}

/// ```typescript
/// turnEvidence(files: readonly string[], usage: BudgetUsage): AgentResult
/// ```
pub fn turn_evidence(
    _files_1: &[String],
    _usage_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "turnEvidence")
}

/// ```typescript
/// afterReplayTurn(session: ReplaySession, state: LoopState, number: number, files: readonly string[], usage: BudgetUsage, evidence = turnEvidence(files, usage)): Promise<boolean>
/// ```
pub fn after_replay_turn(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
    _number_3: f64,
    _files_4: &[String],
    _usage_5: &serde_json::Value,
    _evidence_6: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "afterReplayTurn")
}

/// ```typescript
/// callback_295_57()
/// ```
pub fn after_replay_turn_callback_295_57() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_295_57")
}

/// ```typescript
/// loopSecrets(options: LoopOptions, config: AutopilotConfig)
/// ```
pub fn loop_secrets(
    _options_1: &serde_json::Value,
    _config_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loopSecrets")
}

/// ```typescript
/// proposalUsage(result: AgentResult): BudgetUsage | undefined
/// ```
pub fn proposal_usage(
    _result_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "proposalUsage")
}

/// ```typescript
/// proposalContext(session: ReplaySession, state: LoopState)
/// ```
pub fn proposal_context(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposalContext")
}

/// ```typescript
/// callback_331_61({ id })
/// ```
pub fn proposal_context_callback_331_61(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_331_61")
}

/// ```typescript
/// callback_333_45(id)
/// ```
pub fn proposal_context_callback_333_45(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_333_45")
}

/// ```typescript
/// callback_334_49(packet)
/// ```
pub fn proposal_context_callback_334_49(
    _packet_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_49")
}

/// ```typescript
/// requestLiveTurn(root: string, claude: NonNullable<LoopOptions["claude"]>, admission: LiveAdmission, { prompt, files, containsSecret }: Awaited<ReturnType<typeof proposalContext>>, wallTimeMs: number): Promise<{ stop: string } | { files: string[]; usage: BudgetUsage; agentResult: AgentResult }>
/// ```
pub fn request_live_turn(
    _root_1: &str,
    _claude_2: &serde_json::Value,
    _admission_3: &serde_json::Value,
    _binding_4: &serde_json::Value,
    _wall_time_ms_5: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requestLiveTurn")
}

/// ```typescript
/// callback_358_37([path])
/// ```
pub fn request_live_turn_callback_358_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_358_37")
}

/// ```typescript
/// callback_359_66(path)
/// ```
pub fn request_live_turn_callback_359_66(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_359_66")
}

/// ```typescript
/// check()
/// ```
pub fn request_live_turn_check() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// finish()
/// ```
pub fn request_live_turn_finish() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// callback_362_12()
/// ```
pub fn request_live_turn_callback_362_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_362_12")
}

/// ```typescript
/// livePhase(session: ReplaySession, state: LoopState, claude: NonNullable<LoopOptions["claude"]>)
/// ```
pub fn live_phase(
    _session_1: &serde_json::Value,
    _state_2: &serde_json::Value,
    _claude_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "livePhase")
}

/// ```typescript
/// blockedLiveTurn(summary: string): AgentResult
/// ```
pub fn blocked_live_turn(_summary_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockedLiveTurn")
}

/// ```typescript
/// selectFingerprints(before: ScanResult, selection: Selection)
/// ```
pub fn select_fingerprints(
    _before_1: &crate::types::ScanResult,
    _selection_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectFingerprints")
}

/// ```typescript
/// callback_415_41({ id })
/// ```
pub fn select_fingerprints_callback_415_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_415_41")
}

/// ```typescript
/// contextFingerprint(config: AutopilotConfig, scan: ScanResult)
/// ```
pub fn context_fingerprint(
    _config_1: &serde_json::Value,
    _scan_2: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "contextFingerprint")
}

/// ```typescript
/// createSession(tree: string, checkout: AutopilotCheckout, run: AutopilotRun, options: LoopOptions, test: TestPlan, before: ScanResult, selection: Selection, progress: ReplayProgress, runTests?: RunTests): ReplaySession
/// ```
#[allow(clippy::too_many_arguments)]
pub fn create_session(
    _tree_1: &str,
    _checkout_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _options_4: &serde_json::Value,
    _test_5: &serde_json::Value,
    _before_6: &crate::types::ScanResult,
    _selection_7: &serde_json::Value,
    _progress_8: &serde_json::Value,
    _run_tests_9: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createSession")
}

/// ```typescript
/// run(deadline: number)
/// ```
pub fn create_session_run(_deadline_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// baselineTests(session: ReplaySession): Promise<ContainerTestResult[] | undefined>
/// ```
pub fn baseline_tests(
    _session_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "baselineTests")
}

/// ```typescript
/// callback_452_61()
/// ```
pub fn baseline_tests_callback_452_61() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_452_61")
}

/// ```typescript
/// runCodemods(session: ReplaySession, tree: string, selection: Selection, baseline: ContainerTestResult[]): Promise<boolean>
/// ```
pub fn run_codemods(
    _session_1: &serde_json::Value,
    _tree_2: &str,
    _selection_3: &serde_json::Value,
    _baseline_4: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "runCodemods")
}

/// ```typescript
/// callback_475_62(id)
/// ```
pub fn run_codemods_callback_475_62(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_475_62")
}

/// ```typescript
/// callback_477_100()
/// ```
pub fn run_codemods_callback_477_100() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_477_100")
}

/// ```typescript
/// callback_484_89()
/// ```
pub fn run_codemods_callback_484_89() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_484_89")
}

/// ```typescript
/// runReplayLoop(tree: string, checkout: AutopilotCheckout, run: AutopilotRun, options: LoopOptions, runTests?: RunTests): Promise<boolean>
/// ```
pub fn run_replay_loop(
    _tree_1: &str,
    _checkout_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _options_4: &serde_json::Value,
    _run_tests_5: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "runReplayLoop")
}

/// ```typescript
/// resumeReplayLoop(tree: string, checkout: AutopilotCheckout, run: AutopilotRun, options: LoopOptions, before: ScanResult, runTests?: RunTests): Promise<boolean>
/// ```
pub fn resume_replay_loop(
    _tree_1: &str,
    _checkout_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _options_4: &serde_json::Value,
    _before_5: &crate::types::ScanResult,
    _run_tests_6: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "resumeReplayLoop")
}

/// ```typescript
/// callback_536_48({ id })
/// ```
pub fn resume_replay_loop_callback_536_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_536_48")
}

/// ```typescript
/// callback_540_33(id)
/// ```
pub fn resume_replay_loop_callback_540_33(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_540_33")
}

/// ```typescript
/// callback_563_76()
/// ```
pub fn resume_replay_loop_callback_563_76() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_563_76")
}

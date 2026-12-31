//! Scaffold for `src/autopilot/plan.ts`.

const SOURCE: &str = "src/autopilot/plan.ts";

/// ```typescript
/// selectWave(plan: Plan, options: PlanOptions): Selection
/// ```
pub fn select_wave(
    _plan_1: &crate::types::Plan,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectWave")
}

/// ```typescript
/// callback_33_34(entry)
/// ```
pub fn select_wave_callback_33_34(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_34")
}

/// ```typescript
/// requireCooledDown(root: string, { runtime, version }: UpgradeTarget, scan: ScanResult)
/// ```
pub fn require_cooled_down(
    _root_1: &str,
    _binding_2: &serde_json::Value,
    _scan_3: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requireCooledDown")
}

/// ```typescript
/// waveEcosystems(root: string, index: number): Promise<string[]>
/// ```
pub fn wave_ecosystems(_root_1: &str, _index_2: f64) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "waveEcosystems")
}

/// ```typescript
/// callback_57_43({ id })
/// ```
pub fn wave_ecosystems_callback_57_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_43")
}

/// ```typescript
/// callback_57_77({ detector })
/// ```
pub fn wave_ecosystems_callback_57_77(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_77")
}

/// ```typescript
/// planAutopilot(root: string, run: AutopilotRun, options: PlanOptions)
/// ```
pub fn plan_autopilot(
    _root_1: &str,
    _run_2: &serde_json::Value,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planAutopilot")
}

/// ```typescript
/// callback_67_48({ id, detector })
/// ```
pub fn plan_autopilot_callback_67_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_48")
}

/// ```typescript
/// callback_71_55(id)
/// ```
pub fn plan_autopilot_callback_71_55(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_55")
}

/// ```typescript
/// callback_74_43(item)
/// ```
pub fn plan_autopilot_callback_74_43(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_43")
}

/// ```typescript
/// offlineCodemodIds(scan: ScanResult, selection: Selection, config: AutopilotConfig)
/// ```
pub fn offline_codemod_ids(
    _scan_1: &crate::types::ScanResult,
    _selection_2: &serde_json::Value,
    _config_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "offlineCodemodIds")
}

/// ```typescript
/// callback_79_41({ id })
/// ```
pub fn offline_codemod_ids_callback_79_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_41")
}

/// ```typescript
/// callback_82_32(finding)
/// ```
pub fn offline_codemod_ids_callback_82_32(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_32")
}

/// ```typescript
/// callback_89_46({ diff })
/// ```
pub fn offline_codemod_ids_callback_89_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_46")
}

/// ```typescript
/// callback_96_26({ diff })
/// ```
pub fn offline_codemod_ids_callback_96_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_26")
}

/// ```typescript
/// countFirstWaveCodemods(scan: ScanResult): Promise<number>
/// ```
pub fn count_first_wave_codemods(_scan_1: &crate::types::ScanResult) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "countFirstWaveCodemods")
}

/// ```typescript
/// renderPrompt(scan: ScanResult, root: string, selection: Selection, redact: (text: string) => string): Promise<string>
/// ```
pub fn render_prompt(
    _scan_1: &crate::types::ScanResult,
    _root_2: &str,
    _selection_3: &serde_json::Value,
    _redact_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderPrompt")
}

/// ```typescript
/// callback_116_62(id)
/// ```
pub fn render_prompt_callback_116_62(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_62")
}

/// ```typescript
/// callback_124_29(_key, value: unknown)
/// ```
pub fn render_prompt_callback_124_29(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_29")
}

/// ```typescript
/// renderAutopilotPreview(root: string, plan: Awaited<ReturnType<typeof planAutopilot>>, driver: AutopilotDriver | undefined)
/// ```
pub fn render_autopilot_preview(
    _root_1: &str,
    _plan_2: &serde_json::Value,
    _driver_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renderAutopilotPreview")
}

/// ```typescript
/// callback_138_82()
/// ```
pub fn render_autopilot_preview_callback_138_82() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_82")
}

/// ```typescript
/// callback_145_9({ findingId, title })
/// ```
pub fn render_autopilot_preview_callback_145_9(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_9")
}

/// ```typescript
/// callback_154_21({ command })
/// ```
pub fn render_autopilot_preview_callback_154_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_21")
}

/// ```typescript
/// latestFailures(runs: readonly ContainerTestResult[])
/// ```
pub fn latest_failures(_runs_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "latestFailures")
}

/// ```typescript
/// callback_166_23({ attempts })
/// ```
pub fn latest_failures_callback_166_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_23")
}

/// ```typescript
/// testsPass(runs: readonly ContainerTestResult[]): boolean
/// ```
pub fn tests_pass(_runs_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "testsPass")
}

/// ```typescript
/// callback_170_40({ attempts })
/// ```
pub fn tests_pass_callback_170_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_40")
}

/// ```typescript
/// acceptsBaseline(runs: readonly ContainerTestResult[], allowed: ReadonlySet<string>): boolean
/// ```
pub fn accepts_baseline(
    _runs_1: &[serde_json::Value],
    _allowed_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "acceptsBaseline")
}

/// ```typescript
/// callback_176_21({ attempts })
/// ```
pub fn accepts_baseline_callback_176_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_21")
}

/// ```typescript
/// callback_183_9({ name })
/// ```
pub fn accepts_baseline_callback_176_21_callback_183_9(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_9")
}

/// ```typescript
/// feedback(runs: readonly ContainerTestResult[], files: readonly string[], redact: (text: string) => string): string
/// ```
pub fn feedback(
    _runs_1: &[serde_json::Value],
    _files_2: &[String],
    _redact_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "feedback")
}

/// ```typescript
/// short(value: string, limit: number)
/// ```
pub fn feedback_short(_value_1: &str, _limit_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "short")
}

/// ```typescript
/// callback_203_44({ name, message, file })
/// ```
pub fn feedback_callback_203_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_44")
}

/// ```typescript
/// callback_210_31(file)
/// ```
pub fn feedback_callback_210_31(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_210_31")
}

/// ```typescript
/// replayLoopPrompt(packets: readonly MigrationPacket[], runs: readonly ContainerTestResult[], files: readonly string[], redact: (text: string) => string): string
/// ```
pub fn replay_loop_prompt(
    _packets_1: &[serde_json::Value],
    _runs_2: &[serde_json::Value],
    _files_3: &[String],
    _redact_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "replayLoopPrompt")
}

/// ```typescript
/// callback_233_29(_key, value: unknown)
/// ```
pub fn replay_loop_prompt_callback_233_29(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_233_29")
}

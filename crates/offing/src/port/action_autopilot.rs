//! Scaffold for `src/action-autopilot.ts`.

const SOURCE: &str = "src/action-autopilot.ts";

/// ```typescript
/// output(env: NodeJS.ProcessEnv, name: string, value: string)
/// ```
pub fn output(
    _env_1: &serde_json::Value,
    _name_2: &str,
    _value_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "output")
}

/// ```typescript
/// summary(env: NodeJS.ProcessEnv, message: string)
/// ```
pub fn summary(
    _env_1: &serde_json::Value,
    _message_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "summary")
}

/// ```typescript
/// reportBudget(run: AutopilotRun, budget: AutopilotConfig["budget"] | undefined): string
/// ```
pub fn report_budget(
    _run_1: &serde_json::Value,
    _budget_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reportBudget")
}

/// ```typescript
/// publicationTarget(env: NodeJS.ProcessEnv, workspace: Awaited<ReturnType<typeof autopilotWorkspace>>, wave: number): Omit<PublicationTarget, "base"> | undefined
/// ```
pub fn publication_target(
    _env_1: &serde_json::Value,
    _workspace_2: &serde_json::Value,
    _wave_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "publicationTarget")
}

/// ```typescript
/// publishWave(env: NodeJS.ProcessEnv, target: PublicationTarget, run: AutopilotRun, location: Location, evidence: ReturnType<typeof autopilotEvidence>)
/// ```
pub fn publish_wave(
    _env_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _location_4: &serde_json::Value,
    _evidence_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishWave")
}

/// ```typescript
/// callback_86_5(trees)
/// ```
pub fn publish_wave_callback_86_5(
    _trees_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_5")
}

/// ```typescript
/// runUrl(env: NodeJS.ProcessEnv, repository: string): string | undefined
/// ```
pub fn run_url(
    _env_1: &serde_json::Value,
    _repository_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runUrl")
}

/// ```typescript
/// trackOutcome(env: NodeJS.ProcessEnv, target: Omit<PublicationTarget, "base">, run: AutopilotRun, report: string)
/// ```
pub fn track_outcome(
    _env_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _report_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "trackOutcome")
}

/// ```typescript
/// reportPublication(env: NodeJS.ProcessEnv, target: Pick<PublicationTarget, "urls">, result: Awaited<ReturnType<typeof reconcileAutopilotPullRequest>>)
/// ```
pub fn report_publication(
    _env_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _result_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportPublication")
}

/// ```typescript
/// publishRun(env: NodeJS.ProcessEnv, target: Omit<PublicationTarget, "base"> | undefined, run: AutopilotRun, location: Location, evidence: ReturnType<typeof autopilotEvidence>)
/// ```
pub fn publish_run(
    _env_1: &serde_json::Value,
    _target_2: Option<&serde_json::Value>,
    _run_3: &serde_json::Value,
    _location_4: &serde_json::Value,
    _evidence_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishRun")
}

/// ```typescript
/// requireVerifiedRun(run: AutopilotRun, branch: string)
/// ```
pub fn require_verified_run(
    _run_1: &serde_json::Value,
    _branch_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requireVerifiedRun")
}

/// ```typescript
/// closeReplacedWaves(env: NodeJS.ProcessEnv, target: Omit<PublicationTarget, "base">, root: string, split: readonly string[])
/// ```
pub fn close_replaced_waves(
    _env_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _root_3: &str,
    _split_4: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "closeReplacedWaves")
}

/// ```typescript
/// callback_180_60(path)
/// ```
pub fn close_replaced_waves_callback_180_60(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_180_60")
}

/// ```typescript
/// waveSplit(env: NodeJS.ProcessEnv, target: Omit<PublicationTarget, "base"> | undefined, root: string, wave: number): Promise<(string | undefined)[]>
/// ```
pub fn wave_split(
    _env_1: &serde_json::Value,
    _target_2: Option<&serde_json::Value>,
    _root_3: &str,
    _wave_4: f64,
) -> crate::StubResult<Vec<Option<String>>> {
    crate::stub(SOURCE, "waveSplit")
}

/// ```typescript
/// runActionAutopilot(env: NodeJS.ProcessEnv, runTests?: Parameters<typeof runReplayLoop>[4], createReplay?: Parameters<typeof runReplayLoop>[3]["createReplay"]): Promise<boolean>
/// ```
pub fn run_action_autopilot(
    _env_1: &serde_json::Value,
    _run_tests_2: Option<&serde_json::Value>,
    _create_replay_3: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "runActionAutopilot")
}

/// ```typescript
/// runWave(context: WaveContext, share: Omit<PublicationTarget, "base"> | undefined, ecosystem?: string)
/// ```
pub fn run_wave(
    _context_1: &serde_json::Value,
    _share_2: Option<&serde_json::Value>,
    _ecosystem_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runWave")
}

/// ```typescript
/// callback_245_59(tree, checkout)
/// ```
pub fn run_wave_callback_245_59(
    _tree_1: &serde_json::Value,
    _checkout_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_245_59")
}

/// ```typescript
/// configure(config)
/// ```
pub fn run_wave_callback_245_59_configure(
    _config_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "configure")
}

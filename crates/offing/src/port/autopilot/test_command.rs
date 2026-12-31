//! Scaffold for `src/autopilot/test-command.ts`.

const SOURCE: &str = "src/autopilot/test-command.ts";

/// ```typescript
/// runTestOnly(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_test_only(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runTestOnly")
}

/// ```typescript
/// parseLoop(args: string[], select: SelectPlan)
/// ```
pub fn parse_loop(
    _args_1: &[String],
    _select_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseLoop")
}

/// ```typescript
/// callback_68_18(name)
/// ```
pub fn parse_loop_callback_68_18(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_18")
}

/// ```typescript
/// replayProgressLine(run: AutopilotRun): string
/// ```
pub fn replay_progress_line(_run_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "replayProgressLine")
}

/// ```typescript
/// replayResult(run: AutopilotRun, location: { tree: string; branch: string; record: string }): number
/// ```
pub fn replay_result(
    _run_1: &serde_json::Value,
    _location_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "replayResult")
}

/// ```typescript
/// runReplayLoopCommand(args: string[], ctx: CommandContext, select: SelectPlan, backend?: ReplayBackend): Promise<number>
/// ```
pub fn run_replay_loop_command(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
    _select_3: &serde_json::Value,
    _backend_4: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runReplayLoopCommand")
}

/// ```typescript
/// report(run: AutopilotRun)
/// ```
pub fn run_replay_loop_command_report(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// callback_135_7(tree, checkout, run, before)
/// ```
pub fn run_replay_loop_command_callback_135_7(
    _tree_1: &serde_json::Value,
    _checkout_2: &serde_json::Value,
    _run_3: &serde_json::Value,
    _before_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_7")
}

/// ```typescript
/// callback_142_67(tree, checkout)
/// ```
pub fn run_replay_loop_command_callback_142_67(
    _tree_1: &serde_json::Value,
    _checkout_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_67")
}

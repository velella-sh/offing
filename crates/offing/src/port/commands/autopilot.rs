//! Scaffold for `src/commands/autopilot.ts`.

const SOURCE: &str = "src/commands/autopilot.ts";

/// ```typescript
/// planArguments(waveArg: string | undefined, finding: string | undefined, to: string | undefined)
/// ```
pub fn plan_arguments(
    _wave_arg_1: Option<&str>,
    _finding_2: Option<&str>,
    _to_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planArguments")
}

/// ```typescript
/// undoArguments(positionals: string[])
/// ```
pub fn undo_arguments(_positionals_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "undoArguments")
}

/// ```typescript
/// replayPath(recording: string | undefined, prepare: boolean | undefined): string | undefined
/// ```
pub fn replay_path(
    _recording_1: Option<&str>,
    _prepare_2: Option<bool>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "replayPath")
}

/// ```typescript
/// parseAutopilotArgs(args: string[])
/// ```
pub fn parse_autopilot_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAutopilotArgs")
}

/// ```typescript
/// prepareAutopilot(root: string, options: Exclude<ReturnType<typeof parseAutopilotArgs>, { mode: "undo" }>, run: ReturnType<typeof startRun>): Promise<number>
/// ```
pub fn prepare_autopilot(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _run_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "prepareAutopilot")
}

/// ```typescript
/// callback_100_59(tree)
/// ```
pub fn prepare_autopilot_callback_100_59(
    _tree_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_59")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_141_19(arg)
/// ```
pub fn run_callback_141_19(_arg_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_19")
}

/// ```typescript
/// callback_156_34()
/// ```
pub fn run_callback_156_34() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_34")
}

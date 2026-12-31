//! Scaffold for `src/commands/init.ts`.

const SOURCE: &str = "src/commands/init.ts";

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
/// confirmOnTerminal(summary: string, defaultYes = false): Promise<boolean>
/// ```
pub fn confirm_on_terminal(
    _summary_1: &str,
    _default_yes_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "confirmOnTerminal")
}

/// ```typescript
/// initUsage(): string
/// ```
pub fn init_usage() -> crate::StubResult<String> {
    crate::stub(SOURCE, "initUsage")
}

/// ```typescript
/// agentUsage(): string
/// ```
pub fn agent_usage() -> crate::StubResult<String> {
    crate::stub(SOURCE, "agentUsage")
}

/// ```typescript
/// planned(file: string)
/// ```
pub fn planned(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planned")
}

/// ```typescript
/// done(file: string)
/// ```
pub fn done(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "done")
}

/// ```typescript
/// planned(file: string)
/// ```
pub fn planned_2(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planned")
}

/// ```typescript
/// done(file: string)
/// ```
pub fn done_2(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "done")
}

/// ```typescript
/// planned(file: string)
/// ```
pub fn planned_3(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planned")
}

/// ```typescript
/// done(file: string)
/// ```
pub fn done_3(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "done")
}

/// ```typescript
/// agentSectionReport(change: AgentSectionChange, dryRun: boolean): string
/// ```
pub fn agent_section_report(
    _change_1: &serde_json::Value,
    _dry_run_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "agentSectionReport")
}

/// ```typescript
/// runInitAgent(args: readonly string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_init_agent(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runInitAgent")
}

/// ```typescript
/// callback_145_5(argument, index)
/// ```
pub fn run_init_agent_callback_145_5(
    _argument_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_5")
}

/// ```typescript
/// callback_148_36(argument)
/// ```
pub fn run_init_agent_callback_148_36(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_36")
}

/// ```typescript
/// initFlags(args: readonly string[])
/// ```
pub fn init_flags(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initFlags")
}

/// ```typescript
/// initValueOptions(args: readonly string[])
/// ```
pub fn init_value_options(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initValueOptions")
}

/// ```typescript
/// listHosts(ids: readonly string[]): string
/// ```
pub fn list_hosts(_ids_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "listHosts")
}

/// ```typescript
/// initCombinationProblem(flags: InitFlags, hostIds: readonly string[], ctx: CommandContext): number | undefined
/// ```
pub fn init_combination_problem(
    _flags_1: &serde_json::Value,
    _host_ids_2: &[String],
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "initCombinationProblem")
}

/// ```typescript
/// memoryCombinationProblem(flags: InitFlags, ctx: CommandContext): number | undefined
/// ```
pub fn memory_combination_problem(
    _flags_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "memoryCombinationProblem")
}

/// ```typescript
/// agentHookCombinationProblem(flags: InitFlags, ctx: CommandContext): number | undefined
/// ```
pub fn agent_hook_combination_problem(
    _flags_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "agentHookCombinationProblem")
}

/// ```typescript
/// initValueProblem(flags: InitFlags, values: InitValues, ctx: CommandContext): number | undefined
/// ```
pub fn init_value_problem(
    _flags_1: &serde_json::Value,
    _values_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "initValueProblem")
}

/// ```typescript
/// initWords(args: readonly string[], flags: InitFlags, values: InitValues)
/// ```
pub fn init_words(
    _args_1: &[String],
    _flags_2: &serde_json::Value,
    _values_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initWords")
}

/// ```typescript
/// callback_281_5(argument, index)
/// ```
pub fn init_words_callback_281_5(
    _argument_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_281_5")
}

/// ```typescript
/// callback_288_31(argument)
/// ```
pub fn init_words_callback_288_31(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_31")
}

/// ```typescript
/// parseInitOptions(args: string[], hostIds: readonly string[], ctx: CommandContext): InitOptions | number
/// ```
pub fn parse_init_options(
    _args_1: &[String],
    _host_ids_2: &[String],
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseInitOptions")
}

/// ```typescript
/// bypassNote(): string
/// ```
pub fn bypass_note() -> crate::StubResult<String> {
    crate::stub(SOURCE, "bypassNote")
}

/// ```typescript
/// runPersonalInit(options: InitOptions): Promise<number>
/// ```
pub fn run_personal_init(_options_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runPersonalInit")
}

/// ```typescript
/// callback_328_28()
/// ```
pub fn run_personal_init_callback_328_28() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_328_28")
}

/// ```typescript
/// managedHookLine(manager: string, file: string): string
/// ```
pub fn managed_hook_line(_manager_1: &str, _file_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "managedHookLine")
}

/// ```typescript
/// printHooksResult(result: InitHooksResult, dryRun: boolean, gate: string | undefined): void
/// ```
pub fn print_hooks_result(
    _result_1: &serde_json::Value,
    _dry_run_2: bool,
    _gate_3: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printHooksResult")
}

/// ```typescript
/// runAgentsInit(options: InitOptions): Promise<void>
/// ```
pub fn run_agents_init(_options_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "runAgentsInit")
}

/// ```typescript
/// applyInit(options: InitOptions, ctx: CommandContext): Promise<number>
/// ```
pub fn apply_init(
    _options_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "applyInit")
}

/// ```typescript
/// runInit(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_init(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runInit")
}

/// ```typescript
/// callback_435_17(arg)
/// ```
pub fn run_init_callback_435_17(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_435_17")
}

/// ```typescript
/// callback_440_81(hook)
/// ```
pub fn run_init_callback_440_81(
    _hook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_440_81")
}

/// ```typescript
/// applyAgentHooks(options: InitOptions, ctx: CommandContext): Promise<number>
/// ```
pub fn apply_agent_hooks(
    _options_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "applyAgentHooks")
}

/// ```typescript
/// callback_469_30(candidate)
/// ```
pub fn apply_agent_hooks_callback_469_30(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_469_30")
}

/// ```typescript
/// guidedInit(ctx: CommandContext, options: {
///     root: string;
///     gate: Severity;
///     dryRun?: boolean;
///     file?: AgentFileName;
///     yes?: boolean;
///   }): Promise<number>
/// ```
pub fn guided_init(
    _ctx_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "guidedInit")
}

/// ```typescript
/// unchangedStepLine({ kind, file }: InitStep): string
/// ```
pub fn unchanged_step_line(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unchangedStepLine")
}

/// ```typescript
/// stepLine(line: string, kind: InitStep["kind"], severity: Severity): string
/// ```
pub fn step_line(
    _line_1: &str,
    _kind_2: &serde_json::Value,
    _severity_3: &crate::types::Severity,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stepLine")
}

/// ```typescript
/// printGuidedSteps(steps: InitStep[], dryRun: boolean, gate: Severity): void
/// ```
pub fn print_guided_steps(
    _steps_1: &[serde_json::Value],
    _dry_run_2: bool,
    _gate_3: &crate::types::Severity,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printGuidedSteps")
}

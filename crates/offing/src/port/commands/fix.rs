//! Scaffold for `src/commands/fix.ts`.

const SOURCE: &str = "src/commands/fix.ts";

/// ```typescript
/// validFixArguments(args: readonly string[], positional: readonly string[]): boolean
/// ```
pub fn valid_fix_arguments(
    _args_1: &[String],
    _positional_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validFixArguments")
}

/// ```typescript
/// has(flag: string): boolean
/// ```
pub fn valid_fix_arguments_has(_flag_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "has")
}

/// ```typescript
/// callback_49_42(argument)
/// ```
pub fn valid_fix_arguments_callback_49_42(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_42")
}

/// ```typescript
/// conflictingFlags(has: (flag: string) => boolean): boolean
/// ```
pub fn conflicting_flags(_has_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "conflictingFlags")
}

/// ```typescript
/// invalidVerificationMode(has: (flag: string) => boolean): boolean
/// ```
pub fn invalid_verification_mode(_has_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "invalidVerificationMode")
}

/// ```typescript
/// show(run: FixRun, after: number): Promise<void>
/// ```
pub fn show(_run_1: &serde_json::Value, _after_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "show")
}

/// ```typescript
/// detectorsFor(args: readonly string[])
/// ```
pub fn detectors_for(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectorsFor")
}

/// ```typescript
/// upgradeRuntime(value: string | undefined): UpgradeRuntime | undefined
/// ```
pub fn upgrade_runtime(_value_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "upgradeRuntime")
}

/// ```typescript
/// usageProblem(args: readonly string[], positional: readonly string[], runtime: UpgradeRuntime | undefined): string | undefined
/// ```
pub fn usage_problem(
    _args_1: &[String],
    _positional_2: &[String],
    _runtime_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "usageProblem")
}

/// ```typescript
/// planFor(scanned: ScanResult, runtime: UpgradeRuntime | undefined, checkInputs: boolean): Promise<FixPlan>
/// ```
pub fn plan_for(
    _scanned_1: &crate::types::ScanResult,
    _runtime_2: Option<&serde_json::Value>,
    _check_inputs_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planFor")
}

/// ```typescript
/// reportRefusals(args: readonly string[], refusals: FixPlan["refusals"]): void
/// ```
pub fn report_refusals(
    _args_1: &[String],
    _refusals_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportRefusals")
}

/// ```typescript
/// callback_128_72(flag)
/// ```
pub fn report_refusals_callback_128_72(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_72")
}

/// ```typescript
/// reportWarnings(patches: FixPlan["patches"]): void
/// ```
pub fn report_warnings(_patches_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportWarnings")
}

/// ```typescript
/// callback_134_41(patch)
/// ```
pub fn report_warnings_callback_134_41(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_41")
}

/// ```typescript
/// committedLine(count: number, branch: string, commit: string): string
/// ```
pub fn committed_line(
    _count_1: f64,
    _branch_2: &str,
    _commit_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "committedLine")
}

/// ```typescript
/// fixOnBranch(run: FixRun): Promise<number>
/// ```
pub fn fix_on_branch(_run_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fixOnBranch")
}

/// ```typescript
/// fixWithPullRequest(root: string, ctx: CommandContext, runtime?: UpgradeRuntime): Promise<number>
/// ```
pub fn fix_with_pull_request(
    _root_1: &str,
    _ctx_2: &serde_json::Value,
    _runtime_3: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fixWithPullRequest")
}

/// ```typescript
/// callback_171_13(args)
/// ```
pub fn fix_with_pull_request_callback_171_13(
    _args_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_13")
}

/// ```typescript
/// callback_173_33(url)
/// ```
pub fn fix_with_pull_request_callback_173_33(
    _url_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_33")
}

/// ```typescript
/// printVerificationResult(before: ScanResult, after: ScanResult): void
/// ```
pub fn print_verification_result(
    _before_1: &crate::types::ScanResult,
    _after_2: &crate::types::ScanResult,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printVerificationResult")
}

/// ```typescript
/// fixDryRun(run: FixRun): Promise<number>
/// ```
pub fn fix_dry_run(_run_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fixDryRun")
}

/// ```typescript
/// verifyPlannedFix(run: FixRun): Promise<boolean>
/// ```
pub fn verify_planned_fix(_run_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "verifyPlannedFix")
}

/// ```typescript
/// callback_218_75(root)
/// ```
pub fn verify_planned_fix_callback_218_75(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_75")
}

/// ```typescript
/// finishFix(run: FixRun, branch: boolean, ctx: CommandContext): Promise<number>
/// ```
pub fn finish_fix(
    _run_1: &serde_json::Value,
    _branch_2: bool,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "finishFix")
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
/// callback_266_41(state)
/// ```
pub fn run_callback_266_41(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_266_41")
}

/// ```typescript
/// callback_290_40({ path, diff })
/// ```
pub fn run_callback_266_41_callback_290_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_290_40")
}

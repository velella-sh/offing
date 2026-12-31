//! Scaffold for `src/commands/runtime.ts`.

const SOURCE: &str = "src/commands/runtime.ts";

/// ```typescript
/// optionalFileOperand(value: string | undefined): string | undefined
/// ```
pub fn optional_file_operand(_value_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "optionalFileOperand")
}

/// ```typescript
/// positionalWords(args: readonly string[]): string[]
/// ```
pub fn positional_words(_args_1: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "positionalWords")
}

/// ```typescript
/// preparedConfig(command: string, demo: boolean, pathArgument: string, ctx: CommandContext): Promise<OffingConfig | number | undefined>
/// ```
pub fn prepared_config(
    _command_1: &str,
    _demo_2: bool,
    _path_argument_3: &str,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "preparedConfig")
}

/// ```typescript
/// dataVersionOption(args: readonly string[]): { index: number; value: string | undefined }
/// ```
pub fn data_version_option(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dataVersionOption")
}

/// ```typescript
/// activeDataPin(isUpdate: boolean, flag: string | undefined, config: OffingConfig | undefined): string | undefined
/// ```
pub fn active_data_pin(
    _is_update_1: bool,
    _flag_2: Option<&str>,
    _config_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "activeDataPin")
}

/// ```typescript
/// pinnedData(command: string, isUpdate: boolean, dataPin: string | undefined, ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn pinned_data(
    _command_1: &str,
    _is_update_2: bool,
    _data_pin_3: Option<&str>,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "pinnedData")
}

/// ```typescript
/// dataPhase(command: string, args: readonly string[], config: OffingConfig | undefined, ctx: CommandContext): Promise<ReturnType<typeof dataVersionOption> | number>
/// ```
pub fn data_phase(
    _command_1: &str,
    _args_2: &[String],
    _config_3: Option<&serde_json::Value>,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dataPhase")
}

/// ```typescript
/// prepare(command: string, commandArgs: readonly string[], ctx: CommandContext): Promise<Prepared | number>
/// ```
pub fn prepare(
    _command_1: &str,
    _command_args_2: &[String],
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepare")
}

/// ```typescript
/// optionValue(name: string): string | undefined
/// ```
pub fn prepare_option_value(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "optionValue")
}

/// ```typescript
/// optionValues(name: string): string[]
/// ```
pub fn prepare_option_values(_name_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "optionValues")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_2(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_4(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_5(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_6(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_7(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// taken(state)
/// ```
pub fn taken_8(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "taken")
}

/// ```typescript
/// hasSelectors(state: Prepared): boolean
/// ```
pub fn has_selectors(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasSelectors")
}

/// ```typescript
/// callback_301_3(state)
/// ```
pub fn callback_301_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_3")
}

/// ```typescript
/// callback_305_3(state)
/// ```
pub fn callback_305_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_305_3")
}

/// ```typescript
/// callback_311_3(state)
/// ```
pub fn callback_311_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_311_3")
}

/// ```typescript
/// callback_319_3(state)
/// ```
pub fn callback_319_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_319_3")
}

/// ```typescript
/// callback_324_3(state)
/// ```
pub fn callback_324_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_324_3")
}

/// ```typescript
/// callback_327_42(file)
/// ```
pub fn callback_324_3_callback_327_42(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_327_42")
}

/// ```typescript
/// callback_332_3(state)
/// ```
pub fn callback_332_3(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_332_3")
}

/// ```typescript
/// callback_332_35(flag)
/// ```
pub fn callback_332_3_callback_332_35(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_332_35")
}

/// ```typescript
/// scanSelection(only: string[], exclude: string[]): ScanSelection | undefined
/// ```
pub fn scan_selection(
    _only_1: &[String],
    _exclude_2: &[String],
) -> crate::StubResult<Option<crate::types::ScanSelection>> {
    crate::stub(SOURCE, "scanSelection")
}

/// ```typescript
/// sharedGates(state: Prepared, ctx: CommandContext): Promise<Gated | number>
/// ```
pub fn shared_gates(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sharedGates")
}

/// ```typescript
/// callback_343_37(gate)
/// ```
pub fn shared_gates_callback_343_37(
    _gate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_343_37")
}

/// ```typescript
/// callback_343_65(message)
/// ```
pub fn shared_gates_callback_343_65(
    _message_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_343_65")
}

/// ```typescript
/// allDirectoriesOption(args: readonly string[]): { index: number; directory: string | undefined }
/// ```
pub fn all_directories_option(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "allDirectoriesOption")
}

/// ```typescript
/// repositoryFlagProblem(state: Gated, all: AllDirectories, ctx: CommandContext): number | undefined
/// ```
pub fn repository_flag_problem(
    _state_1: &serde_json::Value,
    _all_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "repositoryFlagProblem")
}

/// ```typescript
/// repositoryPhase(state: Gated, ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn repository_phase(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "repositoryPhase")
}

/// ```typescript
/// preScanPhase(state: Gated, ctx: CommandContext): number | undefined
/// ```
pub fn pre_scan_phase(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "preScanPhase")
}

/// ```typescript
/// afterGates(command: string, args: readonly string[], ctx: CommandContext, handler: (state: Gated) => Promise<number>): Promise<number>
/// ```
pub fn after_gates(
    _command_1: &str,
    _args_2: &[String],
    _ctx_3: &serde_json::Value,
    _handler_4: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "afterGates")
}

/// ```typescript
/// withPrepared(command: string, args: readonly string[], ctx: CommandContext, handler: (state: Prepared) => Promise<number>): Promise<number>
/// ```
pub fn with_prepared(
    _command_1: &str,
    _args_2: &[String],
    _ctx_3: &serde_json::Value,
    _handler_4: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "withPrepared")
}

/// ```typescript
/// runScanPipeline(command: string, args: readonly string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_scan_pipeline(
    _command_1: &str,
    _args_2: &[String],
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runScanPipeline")
}

/// ```typescript
/// isRemoteScan(state: Gated): Promise<boolean>
/// ```
pub fn is_remote_scan(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRemoteScan")
}

/// ```typescript
/// runRemoteScan(state: Gated, ctx: CommandContext): Promise<number>
/// ```
pub fn run_remote_scan(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runRemoteScan")
}

/// ```typescript
/// callback_476_45(directory)
/// ```
pub fn run_remote_scan_callback_476_45(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_476_45")
}

/// ```typescript
/// runArtifactScan(state: Gated, artifact: ReturnType<typeof artifactFlag>, ctx: CommandContext)
/// ```
pub fn run_artifact_scan(
    _state_1: &serde_json::Value,
    _artifact_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runArtifactScan")
}

/// ```typescript
/// runScanFamily(state: Gated, ctx: CommandContext): Promise<number>
/// ```
pub fn run_scan_family(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runScanFamily")
}

/// ```typescript
/// scanWithFilters(state: Gated, ctx: CommandContext): Promise<{ result: ScanResult; asOfValue: string | undefined } | number>
/// ```
pub fn scan_with_filters(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanWithFilters")
}

/// ```typescript
/// scanInput(state: Gated): Promise<ScanResult>
/// ```
pub fn scan_input(_state_1: &serde_json::Value) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanInput")
}

/// ```typescript
/// writeBaselineFile(state: Gated, result: ScanResult): Promise<number>
/// ```
pub fn write_baseline_file(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "writeBaselineFile")
}

/// ```typescript
/// callback_570_53()
/// ```
pub fn write_baseline_file_callback_570_53() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_570_53")
}

/// ```typescript
/// suppressFromBaselines(state: Gated, result: ScanResult, asOfValue: string | undefined, ctx: CommandContext): Promise<{ result: ScanResult; expiredFailure: boolean; suppressed: Finding[] } | number>
/// ```
pub fn suppress_from_baselines(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _as_of_value_3: Option<&str>,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "suppressFromBaselines")
}

/// ```typescript
/// callback_617_46(path)
/// ```
pub fn suppress_from_baselines_callback_617_46(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_617_46")
}

/// ```typescript
/// printFindings(state: Gated, result: ScanResult, asOfValue: string | undefined, ctx: CommandContext, sarifSuppressions: ReporterOptions["sarifSuppressions"]): Promise<number | undefined>
/// ```
pub fn print_findings(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _as_of_value_3: Option<&str>,
    _ctx_4: &serde_json::Value,
    _sarif_suppressions_5: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "printFindings")
}

/// ```typescript
/// printContextPacket(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn print_context_packet(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "printContextPacket")
}

/// ```typescript
/// printIssueReport(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn print_issue_report(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "printIssueReport")
}

/// ```typescript
/// callback_681_40(candidate)
/// ```
pub fn print_issue_report_callback_681_40(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_681_40")
}

/// ```typescript
/// printExplainedFinding(state: Gated, result: ScanResult, ctx: CommandContext): number | undefined
/// ```
pub fn print_explained_finding(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "printExplainedFinding")
}

/// ```typescript
/// callback_705_40(candidate)
/// ```
pub fn print_explained_finding_callback_705_40(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_705_40")
}

/// ```typescript
/// identifyJsonScan(state: Gated, result: ScanResult): Promise<ScanResult>
/// ```
pub fn identify_json_scan(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "identifyJsonScan")
}

/// ```typescript
/// renderScanReport(state: Gated, result: ScanResult, asOfValue: string | undefined, sarifSuppressions: ReporterOptions["sarifSuppressions"]): Promise<string>
/// ```
pub fn render_scan_report(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _as_of_value_3: Option<&str>,
    _sarif_suppressions_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderScanReport")
}

/// ```typescript
/// requireFindingId(findingId: string | undefined): string
/// ```
pub fn require_finding_id(_finding_id_1: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "requireFindingId")
}

/// ```typescript
/// repositoryRootProblem(path: string): Promise<ActionableMessage | undefined>
/// ```
pub fn repository_root_problem(
    _path_1: &str,
) -> crate::StubResult<Option<crate::types::ActionableMessage>> {
    crate::stub(SOURCE, "repositoryRootProblem")
}

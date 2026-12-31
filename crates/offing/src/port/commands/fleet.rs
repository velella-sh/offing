//! Scaffold for `src/commands/fleet.ts`.

const SOURCE: &str = "src/commands/fleet.ts";

/// ```typescript
/// repositoryList(file: string): Promise<string[]>
/// ```
pub fn repository_list(_file_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "repositoryList")
}

/// ```typescript
/// callback_53_53()
/// ```
pub fn repository_list_callback_53_53() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_53")
}

/// ```typescript
/// callback_58_10(line)
/// ```
pub fn repository_list_callback_58_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_10")
}

/// ```typescript
/// callback_59_13(line)
/// ```
pub fn repository_list_callback_59_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_13")
}

/// ```typescript
/// parseFleetArgs(args: string[])
/// ```
pub fn parse_fleet_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFleetArgs")
}

/// ```typescript
/// renderFormat(values: Flags): string
/// ```
pub fn render_format(_values_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFormat")
}

/// ```typescript
/// evidenceScanOptions(values: Flags)
/// ```
pub fn evidence_scan_options(
    _values_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evidenceScanOptions")
}

/// ```typescript
/// selectRepositories(file: string | undefined, pinned: boolean): Promise<Pick<FleetOptions, "pins" | "repositories">>
/// ```
pub fn select_repositories(
    _file_1: Option<&str>,
    _pinned_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectRepositories")
}

/// ```typescript
/// scanOptions(values: Flags, pinned: boolean): Promise<FleetOptions>
/// ```
pub fn scan_options(
    _values_1: &serde_json::Value,
    _pinned_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOptions")
}

/// ```typescript
/// onProgress({ name, status })
/// ```
pub fn scan_options_on_progress(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onProgress")
}

/// ```typescript
/// severityIndex(threshold: string): number
/// ```
pub fn severity_index(_threshold_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "severityIndex")
}

/// ```typescript
/// callback_129_42(value)
/// ```
pub fn severity_index_callback_129_42(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_42")
}

/// ```typescript
/// validateEvidenceFlags(values: Flags, format: string): void
/// ```
pub fn validate_evidence_flags(
    _values_1: &serde_json::Value,
    _format_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateEvidenceFlags")
}

/// ```typescript
/// fleetInvocation(positionals: string[], values: Flags)
/// ```
pub fn fleet_invocation(
    _positionals_1: &[String],
    _values_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetInvocation")
}

/// ```typescript
/// rescue(namespace: string, values: Flags, ctx: CommandContext): Promise<number>
/// ```
pub fn rescue(
    _namespace_1: &str,
    _values_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "rescue")
}

/// ```typescript
/// runAdoption(selected: { namespace: string; pinned: boolean }, values: Flags)
/// ```
pub fn run_adoption(
    _selected_1: &serde_json::Value,
    _values_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runAdoption")
}

/// ```typescript
/// callback_204_67(name)
/// ```
pub fn run_adoption_callback_204_67(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_204_67")
}

/// ```typescript
/// mutationRequested(args: string[]): boolean
/// ```
pub fn mutation_requested(_args_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "mutationRequested")
}

/// ```typescript
/// callback_219_20(argument)
/// ```
pub fn mutation_requested_callback_219_20(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_20")
}

/// ```typescript
/// run(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_237_34(name)
/// ```
pub fn run_callback_237_34(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_237_34")
}

/// ```typescript
/// callback_255_7({ compliance })
/// ```
pub fn run_callback_255_7(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_255_7")
}

/// ```typescript
/// callback_257_71(severity)
/// ```
pub fn run_callback_257_71(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_257_71")
}

/// ```typescript
/// fleetError(error: unknown, ctx: CommandContext): number
/// ```
pub fn fleet_error(
    _error_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fleetError")
}

/// ```typescript
/// callback_280_35(key)
/// ```
pub fn callback_280_35(_key_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_280_35")
}

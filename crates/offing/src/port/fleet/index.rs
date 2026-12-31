//! Scaffold for `src/fleet/index.ts`.

const SOURCE: &str = "src/fleet/index.ts";

/// ```typescript
/// callback_34_41(detector)
/// ```
pub fn callback_34_41(_detector_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_41")
}

/// ```typescript
/// includes(path)
/// ```
pub fn includes(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// callback_37_35(input)
/// ```
pub fn includes_callback_37_35(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_35")
}

/// ```typescript
/// matches(name: string, patterns: readonly string[] = []): boolean
/// ```
pub fn matches(_name_1: &str, _patterns_2: Option<&[String]>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// callback_91_42(pattern)
/// ```
pub fn matches_callback_91_42(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_42")
}

/// ```typescript
/// inRequestedList(name: string, repositories?: readonly string[]): boolean
/// ```
pub fn in_requested_list(
    _name_1: &str,
    _repositories_2: Option<&[String]>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "inRequestedList")
}

/// ```typescript
/// fleetSkipReason(repo: FleetRepository, options: FleetOptions, pinned: boolean): string | undefined
/// ```
pub fn fleet_skip_reason(
    _repo_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _pinned_3: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fleetSkipReason")
}

/// ```typescript
/// callback_107_47(topic)
/// ```
pub fn fleet_skip_reason_callback_107_47(
    _topic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_47")
}

/// ```typescript
/// safeFindings(findings: readonly RollupFinding[]): RollupFinding[]
/// ```
pub fn safe_findings(
    _findings_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "safeFindings")
}

/// ```typescript
/// callback_115_23({ ruleId, severity, deadline })
/// ```
pub fn safe_findings_callback_115_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_23")
}

/// ```typescript
/// selectedInputs(context: FleetContext): FleetSelection
/// ```
pub fn selected_inputs(_context_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectedInputs")
}

/// ```typescript
/// callback_131_61(file)
/// ```
pub fn selected_inputs_callback_131_61(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_61")
}

/// ```typescript
/// includes(file)
/// ```
pub fn selected_inputs_includes(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// scanPinned(context: FleetContext, repository: FleetRepository, commit: string): Promise<PinnedScan>
/// ```
pub fn scan_pinned(
    _context_1: &serde_json::Value,
    _repository_2: &serde_json::Value,
    _commit_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanPinned")
}

/// ```typescript
/// scanOne(repo: FleetRepository, context: FleetContext, options: FleetOptions, pin?: string): Promise<RepositoryScan>
/// ```
pub fn scan_one(
    _repo_1: &serde_json::Value,
    _context_2: &serde_json::Value,
    _options_3: &serde_json::Value,
    _pin_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOne")
}

/// ```typescript
/// callback_212_72()
/// ```
pub fn scan_one_callback_212_72() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_72")
}

/// ```typescript
/// needsPinnedInputs(options: FleetOptions): boolean
/// ```
pub fn needs_pinned_inputs(_options_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "needsPinnedInputs")
}

/// ```typescript
/// fleetContext(host: FleetHost, options: FleetOptions): Promise<FleetContext>
/// ```
pub fn fleet_context(
    _host_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetContext")
}

/// ```typescript
/// fleetInputs(host: FleetHost, namespace: string, pins?: readonly FleetPin[])
/// ```
pub fn fleet_inputs(
    _host_1: &serde_json::Value,
    _namespace_2: &str,
    _pins_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetInputs")
}

/// ```typescript
/// callback_272_21({ repository, branch, commit })
/// ```
pub fn fleet_inputs_callback_272_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_21")
}

/// ```typescript
/// callback_283_68(a, b)
/// ```
pub fn fleet_inputs_callback_283_68(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_283_68")
}

/// ```typescript
/// callback_284_20(repo)
/// ```
pub fn fleet_inputs_callback_284_20(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_284_20")
}

/// ```typescript
/// scanFleet(host: FleetHost, namespace: string, options: FleetOptions = {}): Promise<FleetResult>
/// ```
pub fn scan_fleet(
    _host_1: &serde_json::Value,
    _namespace_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanFleet")
}

/// ```typescript
/// callback_297_58()
/// ```
pub fn scan_fleet_callback_297_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_297_58")
}

/// ```typescript
/// fleetResult(results: readonly RepositoryScan[], context: FleetContext): Promise<FleetResult>
/// ```
pub fn fleet_result(
    _results_1: &[serde_json::Value],
    _context_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetResult")
}

/// ```typescript
/// callback_309_41({ state, findings })
/// ```
pub fn fleet_result_callback_309_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_41")
}

/// ```typescript
/// callback_313_35({ state })
/// ```
pub fn fleet_result_callback_313_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_313_35")
}

/// ```typescript
/// callback_317_37({ lineage })
/// ```
pub fn fleet_result_callback_317_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_37")
}

//! Scaffold for `src/commands/internal/scan-policy.ts`.

const SOURCE: &str = "src/commands/internal/scan-policy.ts";

/// ```typescript
/// scanIgnorePatterns(state: Gated, config: OffingConfig | undefined): readonly string[]
/// ```
pub fn scan_ignore_patterns(
    _state_1: &serde_json::Value,
    _config_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "scanIgnorePatterns")
}

/// ```typescript
/// scanPolicyDay(state: Gated): string
/// ```
pub fn scan_policy_day(_state_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scanPolicyDay")
}

/// ```typescript
/// requestedLookahead(state: Gated): number | undefined
/// ```
pub fn requested_lookahead(_state_1: &serde_json::Value) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "requestedLookahead")
}

/// ```typescript
/// scanGateRules(state: Gated)
/// ```
pub fn scan_gate_rules(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanGateRules")
}

/// ```typescript
/// checkFailWithin(state: Gated, ctx: CommandContext): number | undefined
/// ```
pub fn check_fail_within(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "checkFailWithin")
}

/// ```typescript
/// checkLookahead(state: Gated, ctx: CommandContext): number | undefined
/// ```
pub fn check_lookahead(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "checkLookahead")
}

/// ```typescript
/// checkPolicyReference(state: Gated, ctx: CommandContext): number | undefined
/// ```
pub fn check_policy_reference(
    _state_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "checkPolicyReference")
}

/// ```typescript
/// resolveScanLifecyclePolicy(state: Gated, root: string, config: OffingConfig | undefined)
/// ```
pub fn resolve_scan_lifecycle_policy(
    _state_1: &serde_json::Value,
    _root_2: &str,
    _config_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveScanLifecyclePolicy")
}

/// ```typescript
/// callback_80_12(error: unknown)
/// ```
pub fn resolve_scan_lifecycle_policy_callback_80_12(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_12")
}

/// ```typescript
/// failOnSeverity(state: Gated, result: ScanResult, ctx: CommandContext): number
/// ```
pub fn fail_on_severity(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "failOnSeverity")
}

/// ```typescript
/// callback_90_40(value)
/// ```
pub fn fail_on_severity_callback_90_40(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_40")
}

/// ```typescript
/// scopeToPackages(state: Gated, result: ScanResult): Promise<ScanResult | string>
/// ```
pub fn scope_to_packages(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scopeToPackages")
}

/// ```typescript
/// judgeProject(state: Gated, project: Awaited<ReturnType<typeof scanProjects>>["projects"][number], today: string, rules: ReturnType<typeof scanGateRules>)
/// ```
pub fn judge_project(
    _state_1: &serde_json::Value,
    _project_2: &serde_json::Value,
    _today_3: &str,
    _rules_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeProject")
}

/// ```typescript
/// printByOwner(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn print_by_owner(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "printByOwner")
}

/// ```typescript
/// multiScanPhase(state: Gated, allDirectory: string | undefined, ctx: CommandContext): Promise<number>
/// ```
pub fn multi_scan_phase(
    _state_1: &serde_json::Value,
    _all_directory_2: Option<&str>,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "multiScanPhase")
}

/// ```typescript
/// callback_148_58(flag)
/// ```
pub fn multi_scan_phase_callback_148_58(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_58")
}

/// ```typescript
/// callback_170_57(project)
/// ```
pub fn multi_scan_phase_callback_170_57(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_57")
}

/// ```typescript
/// callback_173_37(sum, project)
/// ```
pub fn multi_scan_phase_callback_173_37(
    _sum_1: &serde_json::Value,
    _project_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_37")
}

/// ```typescript
/// callback_176_40(project)
/// ```
pub fn multi_scan_phase_callback_176_40(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_40")
}

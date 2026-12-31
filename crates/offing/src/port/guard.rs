//! Scaffold for `src/guard.ts`.

const SOURCE: &str = "src/guard.ts";

/// ```typescript
/// parseNpmInstall(args: readonly string[]): GuardRequest
/// ```
pub fn parse_npm_install(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseNpmInstall")
}

/// ```typescript
/// blocksInstall(check: DependencyCheck, failOn: GuardGate = "high"): boolean
/// ```
pub fn blocks_install(
    _check_1: &serde_json::Value,
    _fail_on_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "blocksInstall")
}

/// ```typescript
/// evaluateGuard(checks: readonly GuardCheck[], options: GuardOptions = {}): { allowed: boolean; blockers: GuardCheck[] }
/// ```
pub fn evaluate_guard(
    _checks_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateGuard")
}

/// ```typescript
/// callback_74_5(entry)
/// ```
pub fn evaluate_guard_callback_74_5(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_5")
}

/// ```typescript
/// callback_76_65(entry)
/// ```
pub fn evaluate_guard_callback_76_65(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_65")
}

/// ```typescript
/// checkGuardPackages(packages: readonly GuardPackage[], options: GuardOptions = {}): Promise<GuardCheck[]>
/// ```
pub fn check_guard_packages(
    _packages_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "checkGuardPackages")
}

/// ```typescript
/// callback_86_6(entry: GuardPackage)
/// ```
pub fn check_guard_packages_callback_86_6(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_6")
}

/// ```typescript
/// runPackageManager(request: GuardRequest): number
/// ```
pub fn run_package_manager(_request_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runPackageManager")
}

/// ```typescript
/// callback_102_38(argument)
/// ```
pub fn run_package_manager_callback_102_38(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_38")
}

/// ```typescript
/// callback_104_49(argument)
/// ```
pub fn run_package_manager_callback_104_49(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_49")
}

/// ```typescript
/// requestPackages(request: GuardRequest): GuardPackage[]
/// ```
pub fn request_packages(
    _request_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "requestPackages")
}

/// ```typescript
/// callback_113_36({ package: entry, requirements })
/// ```
pub fn request_packages_callback_113_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_36")
}

/// ```typescript
/// packageLabel(entry: GuardCheck): string
/// ```
pub fn package_label(_entry_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "packageLabel")
}

/// ```typescript
/// renderCheck(entry: GuardCheck): string[]
/// ```
pub fn render_check(_entry_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderCheck")
}

/// ```typescript
/// callback_124_33(finding)
/// ```
pub fn render_check_callback_124_33(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_33")
}

/// ```typescript
/// callback_129_28(source)
/// ```
pub fn render_check_callback_124_33_callback_129_28(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_28")
}

/// ```typescript
/// isAllowed(entry: GuardCheck, options: GuardOptions): boolean
/// ```
pub fn is_allowed(
    _entry_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAllowed")
}

/// ```typescript
/// callback_134_30(purl)
/// ```
pub fn is_allowed_callback_134_30(
    _purl_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_30")
}

/// ```typescript
/// oneLine(value: string): string
/// ```
pub fn one_line(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "oneLine")
}

/// ```typescript
/// findingLines(entry: GuardCheck): string[]
/// ```
pub fn finding_lines(_entry_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingLines")
}

/// ```typescript
/// renderRefusal(request: GuardRequest, blockers: readonly GuardCheck[], options: GuardOptions, noData: string): string
/// ```
pub fn render_refusal(
    _request_1: &serde_json::Value,
    _blockers_2: &[serde_json::Value],
    _options_3: &serde_json::Value,
    _no_data_4: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRefusal")
}

/// ```typescript
/// renderAllowed(request: GuardRequest, blockers: readonly GuardCheck[], options: GuardOptions): string[]
/// ```
pub fn render_allowed(
    _request_1: &serde_json::Value,
    _blockers_2: &[serde_json::Value],
    _options_3: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderAllowed")
}

/// ```typescript
/// callback_190_23(entry)
/// ```
pub fn render_allowed_callback_190_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_23")
}

/// ```typescript
/// runGuard(request: GuardRequest, options: GuardOptions = {}): Promise<GuardResult>
/// ```
pub fn run_guard(
    _request_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runGuard")
}

/// ```typescript
/// callback_198_13(entry)
/// ```
pub fn run_guard_callback_198_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_198_13")
}

/// ```typescript
/// callback_199_10(entry)
/// ```
pub fn run_guard_callback_199_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_10")
}

/// ```typescript
/// callback_205_25(entry)
/// ```
pub fn run_guard_callback_205_25(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_25")
}

/// ```typescript
/// parseGate(value: string | undefined): GuardGate
/// ```
pub fn parse_gate(_value_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGate")
}

/// ```typescript
/// parseAllow(value: string | undefined): string
/// ```
pub fn parse_allow(_value_1: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "parseAllow")
}

/// ```typescript
/// parseGuardOptions(args: readonly string[]): Omit<ParsedGuard, "request">
/// ```
pub fn parse_guard_options(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGuardOptions")
}

/// ```typescript
/// parseGuardArgs(args: readonly string[]): ParsedGuard
/// ```
pub fn parse_guard_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGuardArgs")
}

/// ```typescript
/// guardCommand(args: readonly string[], options: GuardOptions = {}): Promise<GuardResult>
/// ```
pub fn guard_command(
    _args_1: &[String],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "guardCommand")
}

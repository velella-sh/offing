//! Scaffold for `src/doctor.ts`.

const SOURCE: &str = "src/doctor.ts";

/// ```typescript
/// exists(path: string): Promise<boolean>
/// ```
pub fn exists(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// detectContext(environment: Readonly<Record<string, string | undefined>>): DoctorContext
/// ```
pub fn detect_context(_environment_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectContext")
}

/// ```typescript
/// resultStatus(checks: DoctorCheck[]): DoctorResult["summary"]
/// ```
pub fn result_status(_checks_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resultStatus")
}

/// ```typescript
/// callback_108_32(check)
/// ```
pub fn result_status_callback_108_32(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_32")
}

/// ```typescript
/// callback_109_34(check)
/// ```
pub fn result_status_callback_109_34(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_34")
}

/// ```typescript
/// callback_110_32(check)
/// ```
pub fn result_status_callback_110_32(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_32")
}

/// ```typescript
/// readManifest(root: string): Promise<PackageManifest | undefined>
/// ```
pub fn read_manifest(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// runtimeCheck(nodeVersion: string, manifest?: PackageManifest): Promise<DoctorCheck>
/// ```
pub fn runtime_check(
    _node_version_1: &str,
    _manifest_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeCheck")
}

/// ```typescript
/// packageCheck(manifest?: PackageManifest): DoctorCheck
/// ```
pub fn package_check(
    _manifest_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packageCheck")
}

/// ```typescript
/// mcpCheck(installationRoot: string, manifest?: PackageManifest): Promise<DoctorCheck>
/// ```
pub fn mcp_check(
    _installation_root_1: &str,
    _manifest_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mcpCheck")
}

/// ```typescript
/// skillCheck(installationRoot: string): Promise<DoctorCheck>
/// ```
pub fn skill_check(_installation_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "skillCheck")
}

/// ```typescript
/// pluginCheck(checks: DoctorCheck[]): DoctorCheck
/// ```
pub fn plugin_check(_checks_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pluginCheck")
}

/// ```typescript
/// callback_224_13(check)
/// ```
pub fn plugin_check_callback_224_13(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_224_13")
}

/// ```typescript
/// callback_225_12(check)
/// ```
pub fn plugin_check_callback_225_12(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_12")
}

/// ```typescript
/// ciCheck(context: DoctorContext, environment: Readonly<Record<string, string | undefined>>): Promise<DoctorCheck>
/// ```
pub fn ci_check(
    _context_1: &serde_json::Value,
    _environment_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ciCheck")
}

/// ```typescript
/// numeric(match: RegExpMatchArray | null): string | undefined
/// ```
pub fn numeric(_ts_match_1: Option<&serde_json::Value>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "numeric")
}

/// ```typescript
/// major(version: string): string
/// ```
pub fn major(_version_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "major")
}

/// ```typescript
/// majorMinor(version: string): string
/// ```
pub fn major_minor(_version_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "majorMinor")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse_2(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse_3(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse_4(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse_5(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// parse(o)
/// ```
pub fn parse_6(_o_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// runVersionCommand(command, args)
/// ```
pub fn run_version_command(
    _command_1: &serde_json::Value,
    _args_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runVersionCommand")
}

/// ```typescript
/// callback_364_15(resolveOutput)
/// ```
pub fn run_version_command_callback_364_15(
    _resolve_output_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_364_15")
}

/// ```typescript
/// callback_365_72(error, stdout, stderr)
/// ```
pub fn run_version_command_callback_364_15_callback_365_72(
    _error_1: &serde_json::Value,
    _stdout_2: &serde_json::Value,
    _stderr_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_365_72")
}

/// ```typescript
/// diagnoseSystem(options: DoctorOptions = {}): Promise<SystemTool[]>
/// ```
pub fn diagnose_system(
    _options_1: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "diagnoseSystem")
}

/// ```typescript
/// callback_374_25(spec)
/// ```
pub fn diagnose_system_callback_374_25(
    _spec_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_374_25")
}

/// ```typescript
/// callback_380_32(entry)
/// ```
pub fn diagnose_system_callback_380_32(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_380_32")
}

/// ```typescript
/// callback_383_75(rule)
/// ```
pub fn diagnose_system_callback_383_75(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_383_75")
}

/// ```typescript
/// callback_385_22({ spec, version })
/// ```
pub fn diagnose_system_callback_385_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_385_22")
}

/// ```typescript
/// outOfSupportSummary(label: string, { status, deadline: date }: SystemTool): string
/// ```
pub fn out_of_support_summary(
    _label_1: &str,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "outOfSupportSummary")
}

/// ```typescript
/// systemCheck(entry: SystemTool): DoctorCheck
/// ```
pub fn system_check(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "systemCheck")
}

/// ```typescript
/// configCheck(result: ConfigValidationResult): DoctorCheck | undefined
/// ```
pub fn config_check(_result_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "configCheck")
}

/// ```typescript
/// doctorTestPlan(root: string, platform: NodeJS.Platform, environment: NodeJS.ProcessEnv, value: unknown): Promise<TestPlan>
/// ```
pub fn doctor_test_plan(
    _root_1: &str,
    _platform_2: &serde_json::Value,
    _environment_3: &serde_json::Value,
    _value_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "doctorTestPlan")
}

/// ```typescript
/// callback_457_22([executable, ...args])
/// ```
pub fn doctor_test_plan_callback_457_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_457_22")
}

/// ```typescript
/// diagnoseEnvironment(root = ".", options: DoctorOptions = {}): Promise<DoctorResult>
/// ```
pub fn diagnose_environment(
    _root_1: Option<&serde_json::Value>,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diagnoseEnvironment")
}

/// ```typescript
/// renderDoctorText(result: DoctorResult): string
/// ```
pub fn render_doctor_text(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDoctorText")
}

/// ```typescript
/// displayArgument(argument: string): string
/// ```
pub fn display_argument(_argument_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "displayArgument")
}

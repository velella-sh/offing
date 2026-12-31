//! Scaffold for `src/init.ts`.

const SOURCE: &str = "src/init.ts";

/// ```typescript
/// ciWorkflow(gate: Severity): string
/// ```
pub fn ci_workflow(_gate_1: &crate::types::Severity) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ciWorkflow")
}

/// ```typescript
/// exists(path: string): Promise<boolean>
/// ```
pub fn exists(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// callback_88_35()
/// ```
pub fn exists_callback_88_35() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_35")
}

/// ```typescript
/// toHookStep(result: InitHooksResult): InitStep
/// ```
pub fn to_hook_step(_result_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toHookStep")
}

/// ```typescript
/// toAgentStep(entry: SetupEntry): InitStep
/// ```
pub fn to_agent_step(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toAgentStep")
}

/// ```typescript
/// fallbackAgentEntry(root: string, file?: AgentFileName): Promise<SetupEntry>
/// ```
pub fn fallback_agent_entry(
    _root_1: &str,
    _file_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fallbackAgentEntry")
}

/// ```typescript
/// planSiteStarter(root: string): Promise<SiteStarterSuggestion | undefined>
/// ```
pub fn plan_site_starter(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planSiteStarter")
}

/// ```typescript
/// callback_126_73()
/// ```
pub fn plan_site_starter_callback_126_73() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_73")
}

/// ```typescript
/// siteSuggestion(site: SiteStarterSuggestion): string
/// ```
pub fn site_suggestion(_site_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "siteSuggestion")
}

/// ```typescript
/// planInitSetup(input: InitSetupInput): Promise<InitSetupPlan>
/// ```
pub fn plan_init_setup(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planInitSetup")
}

/// ```typescript
/// callback_150_33()
/// ```
pub fn plan_init_setup_callback_150_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_33")
}

/// ```typescript
/// callback_161_58()
/// ```
pub fn plan_init_setup_callback_161_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_58")
}

/// ```typescript
/// callback_183_81()
/// ```
pub fn plan_init_setup_callback_183_81() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_81")
}

/// ```typescript
/// listAnd(parts: readonly string[]): string
/// ```
pub fn list_and(_parts_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "listAnd")
}

/// ```typescript
/// planSummary(plan: InitSetupPlan): string
/// ```
pub fn plan_summary(_plan_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "planSummary")
}

/// ```typescript
/// callback_205_5(step)
/// ```
pub fn plan_summary_callback_205_5(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_5")
}

/// ```typescript
/// callback_207_26(step)
/// ```
pub fn plan_summary_callback_207_26(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_26")
}

/// ```typescript
/// callback_208_50(step)
/// ```
pub fn plan_summary_callback_208_50(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_50")
}

/// ```typescript
/// callback_208_84(step)
/// ```
pub fn plan_summary_callback_208_84(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_84")
}

/// ```typescript
/// callback_209_40(platform)
/// ```
pub fn plan_summary_callback_209_40(
    _platform_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_40")
}

/// ```typescript
/// callback_209_86(platform)
/// ```
pub fn plan_summary_callback_209_86(
    _platform_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_86")
}

/// ```typescript
/// callback_212_26(step)
/// ```
pub fn plan_summary_callback_212_26(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_26")
}

/// ```typescript
/// callback_213_50(step)
/// ```
pub fn plan_summary_callback_213_50(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_50")
}

/// ```typescript
/// callback_213_88(step)
/// ```
pub fn plan_summary_callback_213_88(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_88")
}

/// ```typescript
/// hasWritables(plan: InitSetupPlan): boolean
/// ```
pub fn has_writables(_plan_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasWritables")
}

/// ```typescript
/// callback_224_26(step)
/// ```
pub fn has_writables_callback_224_26(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_224_26")
}

/// ```typescript
/// applyInitSetup(options: { plan: InitSetupPlan; gate: Severity }): Promise<InitSetupResult>
/// ```
pub fn apply_init_setup(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applyInitSetup")
}

/// ```typescript
/// callback_239_58()
/// ```
pub fn apply_init_setup_callback_239_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_58")
}

/// ```typescript
/// initAgent(options: InitAgentOptions): Promise<InitAgentResult>
/// ```
pub fn init_agent(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initAgent")
}

/// ```typescript
/// callback_290_33()
/// ```
pub fn init_agent_callback_290_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_290_33")
}

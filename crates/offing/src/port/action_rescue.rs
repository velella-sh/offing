//! Scaffold for `src/action-rescue.ts`.

const SOURCE: &str = "src/action-rescue.ts";

/// ```typescript
/// rescueRun(env: NodeJS.ProcessEnv): Promise<OrganizationRescue>
/// ```
pub fn rescue_run(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rescueRun")
}

/// ```typescript
/// runActionRescue(env: NodeJS.ProcessEnv, reporting: RescueReporting): Promise<boolean>
/// ```
pub fn run_action_rescue(
    _env_1: &serde_json::Value,
    _reporting_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "runActionRescue")
}

/// ```typescript
/// callback_35_21({ repository, reason })
/// ```
pub fn run_action_rescue_callback_35_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_21")
}

/// ```typescript
/// callback_40_78({ url })
/// ```
pub fn run_action_rescue_callback_40_78(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_78")
}

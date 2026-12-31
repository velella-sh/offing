//! Scaffold for `src/onboarding.ts`.

const SOURCE: &str = "src/onboarding.ts";

/// ```typescript
/// exists(path: string): Promise<boolean>
/// ```
pub fn exists(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// callback_53_35()
/// ```
pub fn exists_callback_53_35() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_35")
}

/// ```typescript
/// detectOnboardingStacks(root: string): Promise<OnboardingStack[]>
/// ```
pub fn detect_onboarding_stacks(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "detectOnboardingStacks")
}

/// ```typescript
/// pinnedCiWorkflow(gate: Severity): string
/// ```
pub fn pinned_ci_workflow(_gate_1: &crate::types::Severity) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pinnedCiWorkflow")
}

/// ```typescript
/// onboardingConfig(stacks: readonly OnboardingStack[], gate: Severity): string
/// ```
pub fn onboarding_config(
    _stacks_1: &[serde_json::Value],
    _gate_2: &crate::types::Severity,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "onboardingConfig")
}

/// ```typescript
/// ignoreForStacks(stacks: readonly OnboardingStack[]): string[]
/// ```
pub fn ignore_for_stacks(_stacks_1: &[serde_json::Value]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ignoreForStacks")
}

/// ```typescript
/// proposeOnboarding(input: OnboardingInput): Promise<OnboardingProposal>
/// ```
pub fn propose_onboarding(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposeOnboarding")
}

/// ```typescript
/// callback_139_33()
/// ```
pub fn propose_onboarding_callback_139_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_33")
}

pub mod first_run;

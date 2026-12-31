//! Scaffold for `src/github-action/onboarding.ts`.

const SOURCE: &str = "src/github-action/onboarding.ts";

/// ```typescript
/// onOnboardingBranch(env: Record<string, string | undefined>): boolean
/// ```
pub fn on_onboarding_branch(_env_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "onOnboardingBranch")
}

/// ```typescript
/// isOnboardingRun(env: Record<string, string | undefined>): Promise<boolean>
/// ```
pub fn is_onboarding_run(_env_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isOnboardingRun")
}

/// ```typescript
/// renderBaselineProposal(path: string, baseline: Baseline): string
/// ```
pub fn render_baseline_proposal(
    _path_1: &str,
    _baseline_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBaselineProposal")
}

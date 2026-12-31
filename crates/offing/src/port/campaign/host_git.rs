//! Scaffold for `src/campaign/host-git.ts`.

const SOURCE: &str = "src/campaign/host-git.ts";

/// ```typescript
/// isolatedGit(directory: string)
/// ```
pub fn isolated_git(_directory_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "isolatedGit")
}

/// ```typescript
/// run(args: string[], operationEnv = env)
/// ```
pub fn isolated_git_run(
    _args_1: &[String],
    _operation_env_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// pushAuthorization(target: HostTarget)
/// ```
pub fn push_authorization(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pushAuthorization")
}

/// ```typescript
/// createCampaignBranch(target: HostTarget, checkout: string, base: string, head: string, branch: string): Promise<void>
/// ```
pub fn create_campaign_branch(
    _target_1: &serde_json::Value,
    _checkout_2: &str,
    _base_3: &str,
    _head_4: &str,
    _branch_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "createCampaignBranch")
}

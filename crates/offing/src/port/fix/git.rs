//! Scaffold for `src/fix/git.ts`.

const SOURCE: &str = "src/fix/git.ts";

/// ```typescript
/// git(root: string, args: string[], input?: string, env?: NodeJS.ProcessEnv): Promise<string>
/// ```
pub fn git(
    _root_1: &str,
    _args_2: &[String],
    _input_3: Option<&str>,
    _env_4: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// applyOnBranch(root: string, patches: FilePatch[], branch: string = FIX_BRANCH): Promise<BranchResult>
/// ```
pub fn apply_on_branch(
    _root_1: &str,
    _patches_2: &[crate::types::FilePatch],
    _branch_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applyOnBranch")
}

/// ```typescript
/// callback_60_41(patch)
/// ```
pub fn apply_on_branch_callback_60_41(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_41")
}

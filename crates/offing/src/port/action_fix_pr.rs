//! Scaffold for `src/action-fix-pr.ts`.

const SOURCE: &str = "src/action-fix-pr.ts";

/// ```typescript
/// githubRequest(target: GitHubTarget, method: string, path: string, body?: unknown): Promise<unknown>
/// ```
pub fn github_request(
    _target_1: &serde_json::Value,
    _method_2: &str,
    _path_3: &str,
    _body_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubRequest")
}

/// ```typescript
/// githubGraphql(target: GitHubTarget, graphqlUrl: string | undefined, query: string, variables: Record<string, unknown>): Promise<unknown>
/// ```
pub fn github_graphql(
    _target_1: &serde_json::Value,
    _graphql_url_2: Option<&str>,
    _query_3: &str,
    _variables_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubGraphql")
}

/// ```typescript
/// autoMergeClient(github: GitHubTarget, graphqlUrl: string | undefined): AutoMergeGitHub
/// ```
pub fn auto_merge_client(
    _github_1: &serde_json::Value,
    _graphql_url_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "autoMergeClient")
}

/// ```typescript
/// rest(path)
/// ```
pub fn auto_merge_client_rest(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rest")
}

/// ```typescript
/// graphql(query, variables)
/// ```
pub fn auto_merge_client_graphql(
    _query_1: &serde_json::Value,
    _variables_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "graphql")
}

/// ```typescript
/// findPullRequest(target: GitHubTarget, branch: string): Promise<PullRequest | undefined>
/// ```
pub fn find_pull_request(
    _target_1: &serde_json::Value,
    _branch_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "findPullRequest")
}

/// ```typescript
/// callback_171_5(pull)
/// ```
pub fn find_pull_request_callback_171_5(
    _pull_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_5")
}

/// ```typescript
/// callback_174_20(pull)
/// ```
pub fn find_pull_request_callback_174_20(
    _pull_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_174_20")
}

/// ```typescript
/// git(root: string, args: string[], input?: string): Promise<string>
/// ```
pub fn git(_root_1: &str, _args_2: &[String], _input_3: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// applyFixesOnBranch(root: string, branch: string, patches: FilePatch[]): Promise<void>
/// ```
pub fn apply_fixes_on_branch(
    _root_1: &str,
    _branch_2: &str,
    _patches_3: &[crate::types::FilePatch],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyFixesOnBranch")
}

/// ```typescript
/// callback_193_41(patch)
/// ```
pub fn apply_fixes_on_branch_callback_193_41(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_41")
}

/// ```typescript
/// isShallow(root: string): Promise<boolean>
/// ```
pub fn is_shallow(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isShallow")
}

/// ```typescript
/// inspectRemoteBranch(root: string, branch: string, owned = (commit: string) => commit === BOT_COMMIT, base = "HEAD"): Promise<RemoteBranch>
/// ```
pub fn inspect_remote_branch(
    _root_1: &str,
    _branch_2: &str,
    _owned_3: Option<&serde_json::Value>,
    _base_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectRemoteBranch")
}

/// ```typescript
/// callback_227_11(commit: string)
/// ```
pub fn inspect_remote_branch_callback_227_11(
    _commit_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_227_11")
}

/// ```typescript
/// pushBranch(root: string, branch: string, remote: RemoteBranch, source = "HEAD"): Promise<void>
/// ```
pub fn push_branch(
    _root_1: &str,
    _branch_2: &str,
    _remote_3: &serde_json::Value,
    _source_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pushBranch")
}

/// ```typescript
/// protectBranch(github: GitHubTarget, existing?: PullRequest): Promise<FixPullRequestOutcome>
/// ```
pub fn protect_branch(
    _github_1: &serde_json::Value,
    _existing_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "protectBranch")
}

/// ```typescript
/// closeStaleFixPullRequest(github: GitHubTarget, root: string, branch: string): Promise<FixPullRequestOutcome>
/// ```
pub fn close_stale_fix_pull_request(
    _github_1: &serde_json::Value,
    _root_2: &str,
    _branch_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "closeStaleFixPullRequest")
}

/// ```typescript
/// limitRefusal(github: GitHubTarget, root: string, existing: PullRequest | undefined): Promise<string | undefined>
/// ```
pub fn limit_refusal(
    _github_1: &serde_json::Value,
    _root_2: &str,
    _existing_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "limitRefusal")
}

/// ```typescript
/// callback_299_52(path)
/// ```
pub fn limit_refusal_callback_299_52(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_299_52")
}

/// ```typescript
/// upsertFixPullRequest(github: GitHubTarget, target: FixPullRequestTarget, branch: string, body: string, fixes: number, existing: PullRequest | undefined, details: { title: string; draft?: boolean } = { title: FIX_PR_TITLE }): Promise<FixPullRequestOutcome>
/// ```
pub fn upsert_fix_pull_request(
    _github_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _branch_3: &str,
    _body_4: &str,
    _fixes_5: f64,
    _existing_6: Option<&serde_json::Value>,
    _details_7: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "upsertFixPullRequest")
}

/// ```typescript
/// ownedAutopilotCommit(commit: string): boolean
/// ```
pub fn owned_autopilot_commit(_commit_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "ownedAutopilotCommit")
}

/// ```typescript
/// setDraft(github: GitHubTarget, graphqlUrl: string | undefined, pull: PullRequest, draft: boolean)
/// ```
pub fn set_draft(
    _github_1: &serde_json::Value,
    _graphql_url_2: Option<&str>,
    _pull_3: &serde_json::Value,
    _draft_4: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setDraft")
}

/// ```typescript
/// ownedAutopilotPull(pull: PullRequest): boolean
/// ```
pub fn owned_autopilot_pull(_pull_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "ownedAutopilotPull")
}

/// ```typescript
/// reusableAutopilotPull(pull: PullRequest | undefined, draft: boolean)
/// ```
pub fn reusable_autopilot_pull(
    _pull_1: Option<&serde_json::Value>,
    _draft_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reusableAutopilotPull")
}

/// ```typescript
/// reconcileAutopilotPullRequest(target: AutopilotPullRequestTarget, proposal?: { head: string; draft: boolean; body: string }): Promise<FixPullRequestOutcome>
/// ```
pub fn reconcile_autopilot_pull_request(
    _target_1: &serde_json::Value,
    _proposal_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reconcileAutopilotPullRequest")
}

/// ```typescript
/// closeAutopilotPull(target: GitHubTarget, existing: PullRequest | undefined): Promise<FixPullRequestOutcome>
/// ```
pub fn close_autopilot_pull(
    _target_1: &serde_json::Value,
    _existing_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "closeAutopilotPull")
}

/// ```typescript
/// applyLabels(github: GitHubTarget, number: number | undefined, labels?: readonly string[]): Promise<string | undefined>
/// ```
pub fn apply_labels(
    _github_1: &serde_json::Value,
    _number_2: Option<f64>,
    _labels_3: Option<&[String]>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "applyLabels")
}

/// ```typescript
/// writeArtifacts(root: string, verification: VerifyResult, confidence: MergeConfidence, plan: FixPlan): Promise<string>
/// ```
pub fn write_artifacts(
    _root_1: &str,
    _verification_2: &serde_json::Value,
    _confidence_3: &serde_json::Value,
    _plan_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "writeArtifacts")
}

/// ```typescript
/// callback_470_37({ fixer, path })
/// ```
pub fn write_artifacts_callback_470_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_470_37")
}

/// ```typescript
/// commitAndVerify(result: ScanResult, target: FixPullRequestTarget, branch: string, plan: FixPlan)
/// ```
pub fn commit_and_verify(
    _result_1: &crate::types::ScanResult,
    _target_2: &serde_json::Value,
    _branch_3: &str,
    _plan_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commitAndVerify")
}

/// ```typescript
/// callback_489_49({ id })
/// ```
pub fn commit_and_verify_callback_489_49(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_489_49")
}

/// ```typescript
/// callback_496_35({ id })
/// ```
pub fn commit_and_verify_callback_496_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_496_35")
}

/// ```typescript
/// publicationStop(github: GitHubTarget, root: string, remote: RemoteBranch, existing: PullRequest | undefined, merging: AutoMergeGitHub, allowed: readonly string[]): Promise<FixPullRequestOutcome | undefined>
/// ```
pub fn publication_stop(
    _github_1: &serde_json::Value,
    _root_2: &str,
    _remote_3: &serde_json::Value,
    _existing_4: Option<&serde_json::Value>,
    _merging_5: &serde_json::Value,
    _allowed_6: &[String],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "publicationStop")
}

/// ```typescript
/// pullRequestPlan(result: ScanResult, target: FixPullRequestTarget)
/// ```
pub fn pull_request_plan(
    _result_1: &crate::types::ScanResult,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pullRequestPlan")
}

/// ```typescript
/// publishFixPullRequest(result: ScanResult, target: FixPullRequestTarget): Promise<FixPullRequestOutcome>
/// ```
pub fn publish_fix_pull_request(
    _result_1: &crate::types::ScanResult,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishFixPullRequest")
}

/// ```typescript
/// publishGroupedFixes(result: ScanResult, target: FixPullRequestTarget): Promise<FixPullRequestOutcome[]>
/// ```
pub fn publish_grouped_fixes(
    _result_1: &crate::types::ScanResult,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "publishGroupedFixes")
}

/// ```typescript
/// callback_598_16({ branch })
/// ```
pub fn publish_grouped_fixes_callback_598_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_598_16")
}

/// ```typescript
/// ecosystemPlans(result: ScanResult, source: ActionSource)
/// ```
pub fn ecosystem_plans(
    _result_1: &crate::types::ScanResult,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ecosystemPlans")
}

/// ```typescript
/// callback_616_59({ detector })
/// ```
pub fn ecosystem_plans_callback_616_59(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_616_59")
}

/// ```typescript
/// callback_617_65({ detector })
/// ```
pub fn ecosystem_plans_callback_617_65(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_617_65")
}

/// ```typescript
/// closeOtherFixPullRequests(result: ScanResult, target: FixPullRequestTarget, wanted: readonly string[], mayOpen: boolean): Promise<FixPullRequestOutcome[]>
/// ```
pub fn close_other_fix_pull_requests(
    _result_1: &crate::types::ScanResult,
    _target_2: &serde_json::Value,
    _wanted_3: &[String],
    _may_open_4: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "closeOtherFixPullRequests")
}

/// ```typescript
/// callback_635_60(path)
/// ```
pub fn close_other_fix_pull_requests_callback_635_60(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_635_60")
}

/// ```typescript
/// fixPublicationSkip(env: Environment, baseBranch: string, fork: boolean): string | undefined
/// ```
pub fn fix_publication_skip(
    _env_1: &serde_json::Value,
    _base_branch_2: &str,
    _fork_3: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fixPublicationSkip")
}

/// ```typescript
/// fixPublicationMessage(done: FixPullRequestOutcome): string
/// ```
pub fn fix_publication_message(_done_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fixPublicationMessage")
}

/// ```typescript
/// fixPublicationFailure(message: string): string
/// ```
pub fn fix_publication_failure(_message_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fixPublicationFailure")
}

/// ```typescript
/// fixPublicationTarget(env: Environment, root: string, baseBranch: string): FixPullRequestTarget | undefined
/// ```
pub fn fix_publication_target(
    _env_1: &serde_json::Value,
    _root_2: &str,
    _base_branch_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fixPublicationTarget")
}

/// ```typescript
/// callback_710_16(label)
/// ```
pub fn fix_publication_target_callback_710_16(
    _label_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_710_16")
}

/// ```typescript
/// summary(reporting: ActionReporting, message: string): Promise<void>
/// ```
pub fn summary(_reporting_1: &serde_json::Value, _message_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "summary")
}

/// ```typescript
/// reportFixPublication(done: FixPullRequestOutcome, reporting: ActionReporting): Promise<void>
/// ```
pub fn report_fix_publication(
    _done_1: &serde_json::Value,
    _reporting_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportFixPublication")
}

/// ```typescript
/// withAutoMerge(target: FixPullRequestTarget, env: Environment): Promise<FixPullRequestTarget>
/// ```
pub fn with_auto_merge(
    _target_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withAutoMerge")
}

/// ```typescript
/// withRuntime(target: FixPullRequestTarget, result: ScanResult, runtime: string): Promise<FixPullRequestTarget>
/// ```
pub fn with_runtime(
    _target_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _runtime_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withRuntime")
}

/// ```typescript
/// setFixOutputs(outcomes: FixPullRequestOutcome[], reporting: ActionReporting): Promise<void>
/// ```
pub fn set_fix_outputs(
    _outcomes_1: &[serde_json::Value],
    _reporting_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setFixOutputs")
}

/// ```typescript
/// callback_761_30({ status })
/// ```
pub fn set_fix_outputs_callback_761_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_761_30")
}

/// ```typescript
/// publishActionFixes(result: ScanResult, env: Environment, repository: { default_branch?: string; fork?: boolean } | undefined, fork: boolean, reporting: ActionReporting): Promise<void>
/// ```
pub fn publish_action_fixes(
    _result_1: &crate::types::ScanResult,
    _env_2: &serde_json::Value,
    _repository_3: Option<&serde_json::Value>,
    _fork_4: bool,
    _reporting_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishActionFixes")
}

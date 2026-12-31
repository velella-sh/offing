//! Scaffold for `src/github-action/pr-context.ts`.

const SOURCE: &str = "src/github-action/pr-context.ts";

/// ```typescript
/// checkoutRefs(repo: string, base: string, head: string, diffMode: boolean)
/// ```
pub fn checkout_refs(
    _repo_1: &str,
    _base_2: &str,
    _head_3: &str,
    _diff_mode_4: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkoutRefs")
}

/// ```typescript
/// scanReceiptTree(repo: string, ref: string, prefix: string): Promise<Finding[]>
/// ```
pub fn scan_receipt_tree(
    _repo_1: &str,
    _ts_ref_2: &str,
    _prefix_3: &str,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "scanReceiptTree")
}

/// ```typescript
/// writeReceipt(outcome: GitHubActionOutcome, repo: string, before: string, prefix: string, afterFindings: Finding[], includes: (finding: Finding) => boolean): Promise<string>
/// ```
pub fn write_receipt(
    _outcome_1: &serde_json::Value,
    _repo_2: &str,
    _before_3: &str,
    _prefix_4: &str,
    _after_findings_5: &[crate::types::Finding],
    _includes_6: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "writeReceipt")
}

/// ```typescript
/// preparePullRequestCountdown(outcome: GitHubActionOutcome, refs: { base?: string | undefined; head?: string | undefined }, receiptUrl?: string): Promise<{ countdown: PullRequestCountdown; receiptPath?: string }>
/// ```
pub fn prepare_pull_request_countdown(
    _outcome_1: &serde_json::Value,
    _refs_2: &serde_json::Value,
    _receipt_url_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "preparePullRequestCountdown")
}

/// ```typescript
/// callback_65_19([path])
/// ```
pub fn prepare_pull_request_countdown_callback_65_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_19")
}

/// ```typescript
/// callback_66_16([path, ranges])
/// ```
pub fn prepare_pull_request_countdown_callback_66_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_16")
}

/// ```typescript
/// callback_69_41(finding)
/// ```
pub fn prepare_pull_request_countdown_callback_69_41(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_41")
}

/// ```typescript
/// callback_73_39({ path })
/// ```
pub fn prepare_pull_request_countdown_callback_73_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_39")
}

/// ```typescript
/// includes({ location }: Finding)
/// ```
pub fn prepare_pull_request_countdown_includes(
    _binding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// callback_75_16(path)
/// ```
pub fn prepare_pull_request_countdown_includes_callback_75_16(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_16")
}

/// ```typescript
/// fetchMissingCommits(root: string, commits: readonly string[]): boolean
/// ```
pub fn fetch_missing_commits(_root_1: &str, _commits_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "fetchMissingCommits")
}

/// ```typescript
/// present(commit: string)
/// ```
pub fn fetch_missing_commits_present(_commit_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "present")
}

/// ```typescript
/// callback_98_34(commit)
/// ```
pub fn fetch_missing_commits_callback_98_34(
    _commit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_34")
}

/// ```typescript
/// callback_101_22(commit)
/// ```
pub fn fetch_missing_commits_callback_101_22(
    _commit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_22")
}

/// ```typescript
/// resolveDiffMode(pr: { base?: { sha?: string }; head?: { sha?: string } } | undefined, root: string, byDefault: boolean): { mode: "diff"; diffRange: string } | undefined
/// ```
pub fn resolve_diff_mode(
    _pr_1: Option<&serde_json::Value>,
    _root_2: &str,
    _by_default_3: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resolveDiffMode")
}

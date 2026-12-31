//! Scaffold for `src/action-agent-review.ts`.

const SOURCE: &str = "src/action-agent-review.ts";

/// ```typescript
/// reviewFindingKey({ ruleId, location }: Finding, path = location.path): string
/// ```
pub fn review_finding_key(
    _binding_1: &crate::types::Finding,
    _path_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reviewFindingKey")
}

/// ```typescript
/// readAgentReviewEvent(env: Env): ReviewEvent | undefined
/// ```
pub fn read_agent_review_event(
    _env_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readAgentReviewEvent")
}

/// ```typescript
/// verifiedBot(row: unknown, commits: ReadonlySet<string>, authors: ReadonlySet<string>): string | undefined
/// ```
pub fn verified_bot(
    _row_1: &serde_json::Value,
    _commits_2: &serde_json::Value,
    _authors_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "verifiedBot")
}

/// ```typescript
/// findCommitter(target: PullRequestCommentTarget, root: string, range: string, authors: ReadonlySet<string>): Promise<string | undefined>
/// ```
pub fn find_committer(
    _target_1: &serde_json::Value,
    _root_2: &str,
    _range_3: &str,
    _authors_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "findCommitter")
}

/// ```typescript
/// safeText(value: string): string
/// ```
pub fn safe_text(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "safeText")
}

/// ```typescript
/// sourceLink(finding: Finding, isPrivate: (text: string) => boolean): string
/// ```
pub fn source_link(
    _finding_1: &crate::types::Finding,
    _is_private_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sourceLink")
}

/// ```typescript
/// deadlineLabel(today: string, deadline: string | undefined): string
/// ```
pub fn deadline_label(_today_1: &str, _deadline_2: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "deadlineLabel")
}

/// ```typescript
/// reviewEntries(outcome: Pick<GitHubActionOutcome, "result">, base: string, head: string, isPrivate: (text: string) => boolean)
/// ```
pub fn review_entries(
    _outcome_1: &serde_json::Value,
    _base_2: &str,
    _head_3: &str,
    _is_private_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewEntries")
}

/// ```typescript
/// callback_128_81(finding): ReviewEntry[]
/// ```
pub fn review_entries_callback_128_81(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_128_81")
}

/// ```typescript
/// targetFor(env: Env, pr: AgentReviewPullRequest | undefined): PullRequestCommentTarget | undefined
/// ```
pub fn target_for(
    _env_1: &serde_json::Value,
    _pr_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "targetFor")
}

/// ```typescript
/// withCommitter(outcome: GitHubActionOutcome, target: PullRequestCommentTarget, pr: AgentReviewPullRequest | undefined, range: string, authors: ReadonlySet<string>): Promise<GitHubActionOutcome>
/// ```
pub fn with_committer(
    _outcome_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _pr_3: Option<&serde_json::Value>,
    _range_4: &str,
    _authors_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withCommitter")
}

/// ```typescript
/// scanRange(outcome: GitHubActionOutcome, pr: AgentReviewPullRequest | undefined)
/// ```
pub fn scan_range(
    _outcome_1: &serde_json::Value,
    _pr_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanRange")
}

/// ```typescript
/// reportAgentReview(outcome: GitHubActionOutcome, env: Env, pr: AgentReviewPullRequest | undefined, event: ReviewEvent | undefined): Promise<AgentReviewReport>
/// ```
pub fn report_agent_review(
    _outcome_1: &serde_json::Value,
    _env_2: &serde_json::Value,
    _pr_3: Option<&serde_json::Value>,
    _event_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportAgentReview")
}

/// ```typescript
/// prepareAgentReview(outcome: Pick<GitHubActionOutcome, "result">, event: ReviewEvent, base: string, head: string, env: Env): Promise<PreparedAgentReview | undefined>
/// ```
pub fn prepare_agent_review(
    _outcome_1: &serde_json::Value,
    _event_2: &serde_json::Value,
    _base_3: &str,
    _head_4: &str,
    _env_5: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "prepareAgentReview")
}

/// ```typescript
/// callback_238_41(comment, index)
/// ```
pub fn prepare_agent_review_callback_238_41(
    _comment_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_238_41")
}

/// ```typescript
/// callback_243_39({ finding })
/// ```
pub fn prepare_agent_review_callback_243_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_243_39")
}

/// ```typescript
/// callback_244_44({ finding, comment })
/// ```
pub fn prepare_agent_review_callback_244_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_244_44")
}

/// ```typescript
/// postAgentReview(outcome: GitHubActionOutcome, target: PullRequestCommentTarget, event: ReviewEvent, base: string, head: string, env: Env): Promise<AgentReviewReport>
/// ```
pub fn post_agent_review(
    _outcome_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _event_3: &serde_json::Value,
    _base_4: &str,
    _head_5: &str,
    _env_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "postAgentReview")
}

/// ```typescript
/// callback_273_92()
/// ```
pub fn post_agent_review_callback_273_92() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_92")
}

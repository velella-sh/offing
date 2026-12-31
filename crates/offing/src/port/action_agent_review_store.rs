//! Scaffold for `src/action-agent-review-store.ts`.

const SOURCE: &str = "src/action-agent-review-store.ts";

/// ```typescript
/// timeout()
/// ```
pub fn timeout() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "timeout")
}

/// ```typescript
/// graphql(target: PullRequestCommentTarget, query: string, variables: RecordValue): Promise<RecordValue>
/// ```
pub fn graphql(
    _target_1: &serde_json::Value,
    _query_2: &str,
    _variables_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "graphql")
}

/// ```typescript
/// requestVariables(target: PullRequestCommentTarget): RecordValue
/// ```
pub fn request_variables(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requestVariables")
}

/// ```typescript
/// requireCurrent(data: RecordValue, draft: ReviewDraft): RecordValue
/// ```
pub fn require_current(
    _data_1: &serde_json::Value,
    _draft_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requireCurrent")
}

/// ```typescript
/// owned(candidate: RecordValue): boolean
/// ```
pub fn owned(_candidate_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "owned")
}

/// ```typescript
/// anchorKey(path: unknown, body: string, line: unknown, start: unknown): string | undefined
/// ```
pub fn anchor_key(
    _path_1: &serde_json::Value,
    _body_2: &str,
    _line_3: &serde_json::Value,
    _start_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "anchorKey")
}

/// ```typescript
/// markAgentComment(comment: SuggestionComment, ruleId: string): SuggestionComment
/// ```
pub fn mark_agent_comment(
    _comment_1: &serde_json::Value,
    _rule_id_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "markAgentComment")
}

/// ```typescript
/// managedThread(value: unknown): ManagedThread | undefined
/// ```
pub fn managed_thread(
    _value_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "managedThread")
}

/// ```typescript
/// latestOwnReviewRequestsChanges(pr: RecordValue): boolean
/// ```
pub fn latest_own_review_requests_changes(_pr_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "latestOwnReviewRequestsChanges")
}

/// ```typescript
/// existingReviews(target: PullRequestCommentTarget, draft: ReviewDraft)
/// ```
pub fn existing_reviews(
    _target_1: &serde_json::Value,
    _draft_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "existingReviews")
}

/// ```typescript
/// updateOwnComment(target: PullRequestCommentTarget, commentId: string, body: string): Promise<void>
/// ```
pub fn update_own_comment(
    _target_1: &serde_json::Value,
    _comment_id_2: &str,
    _body_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "updateOwnComment")
}

/// ```typescript
/// resolveOwnThread(target: PullRequestCommentTarget, threadId: string): Promise<void>
/// ```
pub fn resolve_own_thread(
    _target_1: &serde_json::Value,
    _thread_id_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "resolveOwnThread")
}

/// ```typescript
/// publishAgentReview(target: PullRequestCommentTarget, draft: ReviewDraft, verifyPublisher?: () => Promise<void>): Promise<void>
/// ```
pub fn publish_agent_review(
    _target_1: &serde_json::Value,
    _draft_2: &serde_json::Value,
    _verify_publisher_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishAgentReview")
}

/// ```typescript
/// callback_175_43({ key })
/// ```
pub fn publish_agent_review_callback_175_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_43")
}

/// ```typescript
/// callback_175_65(thread)
/// ```
pub fn publish_agent_review_callback_175_65(
    _thread_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_65")
}

/// ```typescript
/// current(): Promise<void>
/// ```
pub fn publish_agent_review_current() -> crate::StubResult<()> {
    crate::stub(SOURCE, "current")
}

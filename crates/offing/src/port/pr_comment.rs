//! Scaffold for `src/pr-comment.ts`.

const SOURCE: &str = "src/pr-comment.ts";

/// ```typescript
/// githubRequest(target: Pick<PullRequestCommentTarget, "apiUrl" | "token">, method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<unknown>
/// ```
pub fn github_request(
    _target_1: &serde_json::Value,
    _method_2: &str,
    _path_3: &str,
    _body_4: Option<&serde_json::Value>,
    _signal_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubRequest")
}

/// ```typescript
/// listAll<T>(target: PullRequestCommentTarget, path: string): Promise<T[]>
/// ```
pub fn list_all(
    _target_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "listAll")
}

/// ```typescript
/// upsertPullRequestComment(target: PullRequestCommentTarget, body: string): Promise<"created" | "updated">
/// ```
pub fn upsert_pull_request_comment(
    _target_1: &serde_json::Value,
    _body_2: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "upsertPullRequestComment")
}

/// ```typescript
/// callback_76_40()
/// ```
pub fn upsert_pull_request_comment_callback_76_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_40")
}

/// ```typescript
/// callback_84_36(comment)
/// ```
pub fn upsert_pull_request_comment_callback_84_36(
    _comment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_36")
}

/// ```typescript
/// suggestionKey(path: string, start: number | null | undefined, line: number | null | undefined): string
/// ```
pub fn suggestion_key(
    _path_1: &str,
    _start_2: Option<f64>,
    _line_3: Option<f64>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "suggestionKey")
}

/// ```typescript
/// upsertFixSuggestionsReview(target: PullRequestCommentTarget, review: FixSuggestionsReview): Promise<"created" | "updated">
/// ```
pub fn upsert_fix_suggestions_review(
    _target_1: &serde_json::Value,
    _review_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "upsertFixSuggestionsReview")
}

/// ```typescript
/// callback_126_33(candidate)
/// ```
pub fn upsert_fix_suggestions_review_callback_126_33(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_33")
}

//! Scaffold for `src/action-agent-review-fork.ts`.

const SOURCE: &str = "src/action-agent-review-fork.ts";

/// ```typescript
/// sourceOrigin(value: string | undefined): string | undefined
/// ```
pub fn source_origin(_value_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "sourceOrigin")
}

/// ```typescript
/// fetchForkObjects(root: string, run: AuthorizedForkRun, env: ForkReviewEnv): Promise<void>
/// ```
pub fn fetch_fork_objects(
    _root_1: &str,
    _run_2: &serde_json::Value,
    _env_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "fetchForkObjects")
}

/// ```typescript
/// encodePlan(plan: ForkReviewPlan): string
/// ```
pub fn encode_plan(_plan_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "encodePlan")
}

/// ```typescript
/// planComment(value: unknown): value is SuggestionComment
/// ```
pub fn plan_comment(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "planComment")
}

/// ```typescript
/// decodeDraft(value: unknown): ReviewDraft | undefined
/// ```
pub fn decode_draft(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "decodeDraft")
}

/// ```typescript
/// decodePlan(encoded: string | undefined): ForkReviewPlan | undefined
/// ```
pub fn decode_plan(_encoded_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "decodePlan")
}

/// ```typescript
/// expectedRun(plan: ForkReviewPlan, run: AuthorizedForkRun | undefined): run is AuthorizedForkRun
/// ```
pub fn expected_run(
    _plan_1: &serde_json::Value,
    _run_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "expectedRun")
}

/// ```typescript
/// prepareForkReview(run: AuthorizedForkRun, env: ForkReviewEnv): Promise<string | undefined>
/// ```
pub fn prepare_fork_review(
    _run_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "prepareForkReview")
}

/// ```typescript
/// publishForkReview(plan: ForkReviewPlan, env: ForkReviewEnv): Promise<void>
/// ```
pub fn publish_fork_review(
    _plan_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishForkReview")
}

/// ```typescript
/// callback_202_32({ path, body })
/// ```
pub fn publish_fork_review_callback_202_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_32")
}

/// ```typescript
/// callback_203_57()
/// ```
pub fn publish_fork_review_callback_203_57() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_57")
}

/// ```typescript
/// runForkReview(mode: string, env: ForkReviewEnv): Promise<string | undefined>
/// ```
pub fn run_fork_review(
    _mode_1: &str,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runForkReview")
}

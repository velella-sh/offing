//! Scaffold for `src/action-commands.ts`.

const SOURCE: &str = "src/action-commands.ts";

/// ```typescript
/// parseCommentCommand(body: string): CommentParse
/// ```
pub fn parse_comment_command(_body_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCommentCommand")
}

/// ```typescript
/// findCommandLine(body: string): string | undefined
/// ```
pub fn find_command_line(_body_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "findCommandLine")
}

/// ```typescript
/// callback_68_10(candidate)
/// ```
pub fn find_command_line_callback_68_10(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_10")
}

/// ```typescript
/// callback_69_11(candidate)
/// ```
pub fn find_command_line_callback_69_11(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_11")
}

/// ```typescript
/// parseUpgradeArguments(words: readonly string[]): CommentParse
/// ```
pub fn parse_upgrade_arguments(_words_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseUpgradeArguments")
}

/// ```typescript
/// parseExplainArguments(words: readonly string[]): CommentParse
/// ```
pub fn parse_explain_arguments(_words_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseExplainArguments")
}

/// ```typescript
/// parseIgnoreArguments(argumentsText: string): CommentParse
/// ```
pub fn parse_ignore_arguments(_arguments_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseIgnoreArguments")
}

/// ```typescript
/// replyableId(event: IssueCommentPayload): number | undefined
/// ```
pub fn replyable_id(_event_1: &serde_json::Value) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "replyableId")
}

/// ```typescript
/// answerComment(event: IssueCommentPayload, options: AnswerCommandOptions): Promise<CommentDecision>
/// ```
pub fn answer_comment(
    _event_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "answerComment")
}

/// ```typescript
/// callback_159_33(candidate)
/// ```
pub fn answer_comment_callback_159_33(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_33")
}

/// ```typescript
/// replyMarker(commentId: number): string
/// ```
pub fn reply_marker(_comment_id_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "replyMarker")
}

/// ```typescript
/// renderExplainReply(finding: Finding): string
/// ```
pub fn render_explain_reply(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderExplainReply")
}

/// ```typescript
/// callback_192_67(entry)
/// ```
pub fn render_explain_reply_callback_192_67(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_67")
}

/// ```typescript
/// callback_197_59(id)
/// ```
pub fn render_explain_reply_callback_197_59(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_197_59")
}

/// ```typescript
/// renderIgnoreReply(finding: Finding, reason: string, options: IgnoreReplyOptions): string
/// ```
pub fn render_ignore_reply(
    _finding_1: &crate::types::Finding,
    _reason_2: &str,
    _options_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderIgnoreReply")
}

/// ```typescript
/// renderMissingFinding(findingId: string): string
/// ```
pub fn render_missing_finding(_finding_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMissingFinding")
}

/// ```typescript
/// addDays(day: string, days: number): string
/// ```
pub fn add_days(_day_1: &str, _days_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "addDays")
}

/// ```typescript
/// today(): string
/// ```
pub fn today() -> crate::StubResult<String> {
    crate::stub(SOURCE, "today")
}

/// ```typescript
/// code(text: string): string
/// ```
pub fn code(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "code")
}

/// ```typescript
/// linkLabel(text: string): string
/// ```
pub fn link_label(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "linkLabel")
}

/// ```typescript
/// callback_277_35(character)
/// ```
pub fn link_label_callback_277_35(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_277_35")
}

/// ```typescript
/// githubRequest(target: CommentTarget, method: string, path: string, body: unknown, fetchImpl: typeof fetch): Promise<unknown>
/// ```
pub fn github_request(
    _target_1: &serde_json::Value,
    _method_2: &str,
    _path_3: &str,
    _body_4: &serde_json::Value,
    _fetch_impl_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubRequest")
}

/// ```typescript
/// upsertReply(target: CommentTarget, marker: string, body: string, fetchImpl: typeof fetch): Promise<"created" | "updated">
/// ```
pub fn upsert_reply(
    _target_1: &serde_json::Value,
    _marker_2: &str,
    _body_3: &str,
    _fetch_impl_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "upsertReply")
}

/// ```typescript
/// callback_345_36(comment)
/// ```
pub fn upsert_reply_callback_345_36(
    _comment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_345_36")
}

/// ```typescript
/// decideUpgrade(event: IssueCommentPayload, { root, upgrade }: CommentCommandRunOptions, target: CommentTarget): Promise<CommentDecision | undefined>
/// ```
pub fn decide_upgrade(
    _event_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
    _target_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "decideUpgrade")
}

/// ```typescript
/// decideComment(event: IssueCommentPayload, options: CommentCommandRunOptions, target: CommentTarget): Promise<CommentDecision>
/// ```
pub fn decide_comment(
    _event_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _target_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decideComment")
}

/// ```typescript
/// loadFindings()
/// ```
pub fn decide_comment_load_findings() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadFindings")
}

/// ```typescript
/// runCommentCommands(options: CommentCommandRunOptions): Promise<"replied" | "skipped">
/// ```
pub fn run_comment_commands(_options_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runCommentCommands")
}

/// ```typescript
/// answerCommentRun(env: Record<string, string | undefined>, root: string): Promise<boolean>
/// ```
pub fn answer_comment_run(_env_1: &serde_json::Value, _root_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "answerCommentRun")
}

//! Scaffold for `src/github-action/diff.ts`.

const SOURCE: &str = "src/github-action/diff.ts";

/// ```typescript
/// unquotePath(header: string): string
/// ```
pub fn unquote_path(_header_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unquotePath")
}

/// ```typescript
/// callback_14_35(_, escape: string)
/// ```
pub fn unquote_path_callback_14_35(
    _unnamed_1: &serde_json::Value,
    _escape_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_35")
}

/// ```typescript
/// parseChangedLines(diff: string): Map<string, LineRange[]>
/// ```
pub fn parse_changed_lines(_diff_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseChangedLines")
}

/// ```typescript
/// selectChangedAnnotations(findings: readonly Finding[], changed: ReadonlyMap<string, readonly LineRange[]>): { annotated: Finding[]; unannotated: Finding[] }
/// ```
pub fn select_changed_annotations(
    _findings_1: &[crate::types::Finding],
    _changed_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectChangedAnnotations")
}

/// ```typescript
/// callback_55_43(range)
/// ```
pub fn select_changed_annotations_callback_55_43(
    _range_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_43")
}

/// ```typescript
/// changedLines(root: string, range: string): Map<string, LineRange[]>
/// ```
pub fn changed_lines(_root_1: &str, _range_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "changedLines")
}

/// ```typescript
/// suggestionsFromPatch(path: string, patch: string, complete = false): FixSuggestion[]
/// ```
pub fn suggestions_from_patch(
    _path_1: &str,
    _patch_2: &str,
    _complete_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "suggestionsFromPatch")
}

/// ```typescript
/// flush(): void
/// ```
pub fn suggestions_from_patch_flush() -> crate::StubResult<()> {
    crate::stub(SOURCE, "flush")
}

/// ```typescript
/// planFixSuggestions(result: ScanResult, changed: ReadonlyMap<string, readonly LineRange[]>): Promise<FixSuggestion[]>
/// ```
pub fn plan_fix_suggestions(
    _result_1: &crate::types::ScanResult,
    _changed_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "planFixSuggestions")
}

/// ```typescript
/// callback_163_9(_, offset)
/// ```
pub fn plan_fix_suggestions_callback_163_9(
    _unnamed_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_9")
}

/// ```typescript
/// callback_165_59(line)
/// ```
pub fn plan_fix_suggestions_callback_165_59(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_59")
}

/// ```typescript
/// callback_166_21(range)
/// ```
pub fn plan_fix_suggestions_callback_165_59_callback_166_21(
    _range_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_21")
}

/// ```typescript
/// callback_172_5(left, right)
/// ```
pub fn plan_fix_suggestions_callback_172_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_5")
}

/// ```typescript
/// renderSuggestion(replacement: readonly string[]): string
/// ```
pub fn render_suggestion(_replacement_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSuggestion")
}

/// ```typescript
/// suggestionComment(suggestion: FixSuggestion): SuggestionComment
/// ```
pub fn suggestion_comment(
    _suggestion_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "suggestionComment")
}

/// ```typescript
/// renderSuggestionReview(count: number): string
/// ```
pub fn render_suggestion_review(_count_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSuggestionReview")
}

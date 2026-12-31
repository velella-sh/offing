//! Scaffold for `src/fix-pr-body.ts`.

const SOURCE: &str = "src/fix-pr-body.ts";

/// ```typescript
/// cell(value: string): string
/// ```
pub fn cell(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cell")
}

/// ```typescript
/// callback_39_24(character)
/// ```
pub fn cell_callback_39_24(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_24")
}

/// ```typescript
/// callback_40_30(character)
/// ```
pub fn cell_callback_40_30(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_30")
}

/// ```typescript
/// code(value: string): string
/// ```
pub fn code(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "code")
}

/// ```typescript
/// callback_46_52(max, run)
/// ```
pub fn code_callback_46_52(
    _max_1: &serde_json::Value,
    _run_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_52")
}

/// ```typescript
/// evidence(finding: Finding): string
/// ```
pub fn evidence(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "evidence")
}

/// ```typescript
/// fixRows(input: FixPullRequestBody, limit: number): string[]
/// ```
pub fn fix_rows(_input_1: &serde_json::Value, _limit_2: f64) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "fixRows")
}

/// ```typescript
/// details(title: string, labels: readonly string[], limit: number): string[]
/// ```
pub fn details(
    _title_1: &str,
    _labels_2: &[String],
    _limit_3: f64,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "details")
}

/// ```typescript
/// patchRows(patches: readonly FixerPatch[]): string[]
/// ```
pub fn patch_rows(_patches_1: &[serde_json::Value]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "patchRows")
}

/// ```typescript
/// callback_90_11([left], [right])
/// ```
pub fn patch_rows_callback_90_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_11")
}

/// ```typescript
/// callback_91_10([fixer, paths])
/// ```
pub fn patch_rows_callback_91_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_10")
}

/// ```typescript
/// refusalRows(refusals: readonly FixRefusal[]): string[]
/// ```
pub fn refusal_rows(_refusals_1: &[crate::types::FixRefusal]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "refusalRows")
}

/// ```typescript
/// callback_95_23({ fixer, findingId, path, line, reason })
/// ```
pub fn refusal_rows_callback_95_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_23")
}

/// ```typescript
/// artifactLine({ artifactUrl, confidence }: FixPullRequestBody): string
/// ```
pub fn artifact_line(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "artifactLine")
}

/// ```typescript
/// callback_106_28(name)
/// ```
pub fn artifact_line_callback_106_28(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_28")
}

/// ```typescript
/// renderFixPullRequestBody(input: FixPullRequestBody): string
/// ```
pub fn render_fix_pull_request_body(_input_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFixPullRequestBody")
}

/// ```typescript
/// callback_118_42(patch)
/// ```
pub fn render_fix_pull_request_body_callback_118_42(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_42")
}

/// ```typescript
/// callback_118_79(warning)
/// ```
pub fn render_fix_pull_request_body_callback_118_79(
    _warning_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_79")
}

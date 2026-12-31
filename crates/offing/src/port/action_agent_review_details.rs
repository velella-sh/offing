//! Scaffold for `src/action-agent-review-details.ts`.

const SOURCE: &str = "src/action-agent-review-details.ts";

/// ```typescript
/// reviewPrivateText(env: Record<string, string | undefined>, root: string): ContainsPrivateText
/// ```
pub fn review_private_text(
    _env_1: &serde_json::Value,
    _root_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewPrivateText")
}

/// ```typescript
/// callback_33_41(name)
/// ```
pub fn review_private_text_callback_33_41(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_41")
}

/// ```typescript
/// callback_35_10(text)
/// ```
pub fn review_private_text_callback_35_10(
    _text_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_10")
}

/// ```typescript
/// portablePath(path: string): boolean
/// ```
pub fn portable_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "portablePath")
}

/// ```typescript
/// callback_56_28(character)
/// ```
pub fn portable_path_callback_56_28(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_28")
}

/// ```typescript
/// callback_57_27(part)
/// ```
pub fn portable_path_callback_57_27(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_27")
}

/// ```typescript
/// findingPaths(finding: Finding): IterableIterator<string>
/// ```
pub fn finding_paths(_finding_1: &crate::types::Finding) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findingPaths")
}

/// ```typescript
/// snapshotPaths(entries: readonly ReviewEntry[]): Set<string> | undefined
/// ```
pub fn snapshot_paths(
    _entries_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "snapshotPaths")
}

/// ```typescript
/// copyHeadFiles(root: string, head: string, destination: string, paths: ReadonlySet<string>): Promise<boolean>
/// ```
pub fn copy_head_files(
    _root_1: &str,
    _head_2: &str,
    _destination_3: &str,
    _paths_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "copyHeadFiles")
}

/// ```typescript
/// deterministicSuggestion(result: ScanResult, finding: Finding, comment: SuggestionComment, changed: readonly LineRange[], isPrivate: ContainsPrivateText): Promise<SuggestionComment>
/// ```
pub fn deterministic_suggestion(
    _result_1: &crate::types::ScanResult,
    _finding_2: &crate::types::Finding,
    _comment_3: &serde_json::Value,
    _changed_4: &[serde_json::Value],
    _is_private_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "deterministicSuggestion")
}

/// ```typescript
/// callback_113_35(line)
/// ```
pub fn deterministic_suggestion_callback_113_35(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_35")
}

/// ```typescript
/// callback_119_23(range)
/// ```
pub fn deterministic_suggestion_callback_119_23(
    _range_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_23")
}

/// ```typescript
/// artifactLink(env: Record<string, string | undefined>): string | undefined
/// ```
pub fn artifact_link(_env_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "artifactLink")
}

/// ```typescript
/// packetWriter(result: ScanResult, env: Record<string, string | undefined>, isPrivate: ContainsPrivateText)
/// ```
pub fn packet_writer(
    _result_1: &crate::types::ScanResult,
    _env_2: &serde_json::Value,
    _is_private_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packetWriter")
}

/// ```typescript
/// write(finding: Finding): Promise<string>
/// ```
pub fn packet_writer_write(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// callback_152_40(usage)
/// ```
pub fn packet_writer_write_callback_152_40(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_40")
}

/// ```typescript
/// callback_162_7(_key, value: unknown)
/// ```
pub fn packet_writer_write_callback_162_7(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_7")
}

/// ```typescript
/// addReviewDetails(result: ScanResult, head: string, entries: readonly ReviewEntry[], changed: ReadonlyMap<string, readonly LineRange[]>, env: Record<string, string | undefined>, isPrivate: ContainsPrivateText): Promise<ReviewDetails>
/// ```
pub fn add_review_details(
    _result_1: &crate::types::ScanResult,
    _head_2: &str,
    _entries_3: &[serde_json::Value],
    _changed_4: &serde_json::Value,
    _env_5: &serde_json::Value,
    _is_private_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "addReviewDetails")
}

/// ```typescript
/// fallback()
/// ```
pub fn add_review_details_fallback() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fallback")
}

/// ```typescript
/// callback_187_27({ comment })
/// ```
pub fn add_review_details_fallback_callback_187_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_187_27")
}

/// ```typescript
/// callback_192_73()
/// ```
pub fn add_review_details_callback_192_73() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_73")
}

/// ```typescript
/// callback_194_79()
/// ```
pub fn add_review_details_callback_194_79() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_194_79")
}

/// ```typescript
/// callback_205_58()
/// ```
pub fn add_review_details_callback_205_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_58")
}

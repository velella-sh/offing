//! Scaffold for `src/report-issue.ts`.

const SOURCE: &str = "src/report-issue.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn report_issue_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// redactLine(line: string, root: string): string
/// ```
pub fn redact_line(_line_1: &str, _root_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "redactLine")
}

/// ```typescript
/// redactPath(path: string): string
/// ```
pub fn redact_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "redactPath")
}

/// ```typescript
/// readExcerpt(target: string, finding: Finding, absoluteRoot: string): Promise<{ excerpt: string; firstLine: number }>
/// ```
pub fn read_excerpt(
    _target_1: &str,
    _finding_2: &crate::types::Finding,
    _absolute_root_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readExcerpt")
}

/// ```typescript
/// callback_50_12(text)
/// ```
pub fn read_excerpt_callback_50_12(
    _text_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_12")
}

/// ```typescript
/// createIssueReport(root: string, finding: Finding): Promise<string>
/// ```
pub fn create_issue_report(
    _root_1: &str,
    _finding_2: &crate::types::Finding,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "createIssueReport")
}

/// ```typescript
/// callback_74_39(source)
/// ```
pub fn create_issue_report_callback_74_39(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_39")
}

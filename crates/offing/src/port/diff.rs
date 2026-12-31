//! Scaffold for `src/diff.ts`.

const SOURCE: &str = "src/diff.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn diff_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// parseRange(range: string): { base: string; head: string }
/// ```
pub fn parse_range(_range_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseRange")
}

/// ```typescript
/// stderrMessage(error: unknown): string | undefined
/// ```
pub fn stderr_message(_error_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stderrMessage")
}

/// ```typescript
/// git(root: string, args: string[], input?: Buffer, maxBuffer = MAX_ARCHIVE_BYTES): Buffer
/// ```
pub fn git(
    _root_1: &str,
    _args_2: &[String],
    _input_3: Option<&serde_json::Value>,
    _max_buffer_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// exportRef(root: string, ref: string, directory: string, paths?: readonly string[]): void
/// ```
pub fn export_ref(
    _root_1: &str,
    _ts_ref_2: &str,
    _directory_3: &str,
    _paths_4: Option<&[String]>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "exportRef")
}

/// ```typescript
/// callback_71_34(path)
/// ```
pub fn export_ref_callback_71_34(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_34")
}

/// ```typescript
/// scanRef(root: string, ref: string, detectors: readonly Detector[]): Promise<Finding[]>
/// ```
pub fn scan_ref(
    _root_1: &str,
    _ts_ref_2: &str,
    _detectors_3: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "scanRef")
}

/// ```typescript
/// byFingerprint(findings: readonly Finding[]): Map<string, Finding[]>
/// ```
pub fn by_fingerprint(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "byFingerprint")
}

/// ```typescript
/// compareFindings(base: readonly Finding[], head: readonly Finding[]): { introduced: Finding[]; fixed: Finding[]; unchanged: number }
/// ```
pub fn compare_findings(
    _base_1: &[crate::types::Finding],
    _head_2: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareFindings")
}

/// ```typescript
/// order(left: Finding, right: Finding): number
/// ```
pub fn compare_findings_order(
    _left_1: &crate::types::Finding,
    _right_2: &crate::types::Finding,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "order")
}

/// ```typescript
/// diffRefs(root: string, range: string, detectors: readonly Detector[]): Promise<DiffResult>
/// ```
pub fn diff_refs(
    _root_1: &str,
    _range_2: &str,
    _detectors_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diffRefs")
}

/// ```typescript
/// renderDiffText(result: DiffResult): string
/// ```
pub fn render_diff_text(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDiffText")
}

/// ```typescript
/// section(title: string, findings: Finding[]): void
/// ```
pub fn render_diff_text_section(
    _title_1: &str,
    _findings_2: &[crate::types::Finding],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "section")
}

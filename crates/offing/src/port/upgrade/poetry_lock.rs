//! Scaffold for `src/upgrade/poetry-lock.ts`.

const SOURCE: &str = "src/upgrade/poetry-lock.ts";

/// ```typescript
/// asRecord(value: unknown): UnknownRecord | undefined
/// ```
pub fn as_record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asRecord")
}

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// packageFieldLines(contents: string): Array<Map<string, number>>
/// ```
pub fn package_field_lines(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packageFieldLines")
}

/// ```typescript
/// groupNames(metadata: UnknownRecord): string[]
/// ```
pub fn group_names(_metadata_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "groupNames")
}

/// ```typescript
/// callback_60_15(group): group is string
/// ```
pub fn group_names_callback_60_15(_group_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_60_15")
}

/// ```typescript
/// callback_61_12(group)
/// ```
pub fn group_names_callback_61_12(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_12")
}

/// ```typescript
/// makeIssue(level: UpgradeIssue["level"], subject: string, path: string, line: number | undefined, reason: string, evidence: UpgradeIssue["evidence"]): UpgradeIssue
/// ```
pub fn make_issue(
    _level_1: &serde_json::Value,
    _subject_2: &str,
    _path_3: &str,
    _line_4: Option<f64>,
    _reason_5: &str,
    _evidence_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makeIssue")
}

/// ```typescript
/// poetryPythonSpecifier(document: UnknownRecord): string | undefined
/// ```
pub fn poetry_python_specifier(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "poetryPythonSpecifier")
}

/// ```typescript
/// pyprojectPythonLine(contents: string): number
/// ```
pub fn pyproject_python_line(_contents_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "pyprojectPythonLine")
}

/// ```typescript
/// packageIssue(value: unknown, block: Map<string, number> | undefined, version: string): UpgradeIssue | undefined
/// ```
pub fn package_issue(
    _value_1: &serde_json::Value,
    _block_2: Option<&serde_json::Value>,
    _version_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageIssue")
}

/// ```typescript
/// groupIssue(metadata: UnknownRecord, subject: string, specifier: string, line: number | undefined, version: string): UpgradeIssue
/// ```
pub fn group_issue(
    _metadata_1: &serde_json::Value,
    _subject_2: &str,
    _specifier_3: &str,
    _line_4: Option<f64>,
    _version_5: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupIssue")
}

/// ```typescript
/// lockIssues(document: UnknownRecord | undefined, contents: string, version: string): UpgradeIssue[]
/// ```
pub fn lock_issues(
    _document_1: Option<&serde_json::Value>,
    _contents_2: &str,
    _version_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lockIssues")
}

/// ```typescript
/// manifestIssue(contents: string, version: string): UpgradeIssue | undefined
/// ```
pub fn manifest_issue(
    _contents_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "manifestIssue")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn poetry_lock_analyzer_applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn poetry_lock_analyzer_analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

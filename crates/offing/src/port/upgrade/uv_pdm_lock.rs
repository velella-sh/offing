//! Scaffold for `src/upgrade/uv-pdm-lock.ts`.

const SOURCE: &str = "src/upgrade/uv-pdm-lock.ts";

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
/// targetRelease(target: UpgradeTarget): PythonTarget | undefined
/// ```
pub fn target_release(
    _target_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "targetRelease")
}

/// ```typescript
/// pad(release: readonly number[], length: number): ParsedVersion
/// ```
pub fn target_release_pad(
    _release_1: &[f64],
    _length_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pad")
}

/// ```typescript
/// callback_37_37(_unused, index)
/// ```
pub fn target_release_pad_callback_37_37(
    _unused_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_37")
}

/// ```typescript
/// scanLines(contents: string): LockLines
/// ```
pub fn scan_lines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanLines")
}

/// ```typescript
/// isMainGroup(groups: unknown): boolean
/// ```
pub fn is_main_group(_groups_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMainGroup")
}

/// ```typescript
/// callback_98_13(group): group is string
/// ```
pub fn is_main_group_callback_98_13(_group_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_98_13")
}

/// ```typescript
/// callback_99_10(group)
/// ```
pub fn is_main_group_callback_99_10(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_10")
}

/// ```typescript
/// "==="(comparison)
/// ```
pub fn unnamed(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"===\"")
}

/// ```typescript
/// "=="(comparison)
/// ```
pub fn unnamed_2(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"==\"")
}

/// ```typescript
/// "!="(comparison)
/// ```
pub fn unnamed_3(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"!=\"")
}

/// ```typescript
/// ">="(comparison)
/// ```
pub fn unnamed_4(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\">=\"")
}

/// ```typescript
/// "<="(comparison)
/// ```
pub fn unnamed_5(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"<=\"")
}

/// ```typescript
/// ">"(comparison)
/// ```
pub fn unnamed_6(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\">\"")
}

/// ```typescript
/// "<"(comparison)
/// ```
pub fn unnamed_7(_comparison_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"<\"")
}

/// ```typescript
/// holdsComparator(operator: string, comparison: number): boolean
/// ```
pub fn holds_comparator(_operator_1: &str, _comparison_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "holdsComparator")
}

/// ```typescript
/// parseMarkerClause(text: string): MarkerClause | "unknown" | undefined
/// ```
pub fn parse_marker_clause(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseMarkerClause")
}

/// ```typescript
/// clauseHolds(clause: MarkerClause, target: PythonTarget | undefined): boolean | undefined
/// ```
pub fn clause_holds(
    _clause_1: &serde_json::Value,
    _target_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "clauseHolds")
}

/// ```typescript
/// evaluateMarker(marker: string, target: PythonTarget | undefined): BoundVerdict
/// ```
pub fn evaluate_marker(
    _marker_1: &str,
    _target_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateMarker")
}

/// ```typescript
/// parsePythonTag(tag: string): "any" | MinorRelease | undefined
/// ```
pub fn parse_python_tag(_tag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePythonTag")
}

/// ```typescript
/// wheelPythonTag(url: string): { tag: string; abi: string; bound: "any" | MinorRelease | undefined } | undefined
/// ```
pub fn wheel_python_tag(_url_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "wheelPythonTag")
}

/// ```typescript
/// compareMinors(left: MinorRelease, right: MinorRelease): number
/// ```
pub fn compare_minors(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareMinors")
}

/// ```typescript
/// evaluateMarkers(markers: unknown, lines: BlockLines, target: PythonTarget | undefined): BoundEvidence | undefined
/// ```
pub fn evaluate_markers(
    _markers_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _target_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "evaluateMarkers")
}

/// ```typescript
/// callback_218_47(marker)
/// ```
pub fn evaluate_markers_callback_218_47(
    _marker_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_47")
}

/// ```typescript
/// callback_221_32(marker)
/// ```
pub fn evaluate_markers_callback_221_32(
    _marker_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_32")
}

/// ```typescript
/// wheelAllows(bound: KnownWheel, target: PythonTarget | undefined): boolean
/// ```
pub fn wheel_allows(
    _bound_1: &serde_json::Value,
    _target_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "wheelAllows")
}

/// ```typescript
/// readKnownWheels(wheels: unknown[], wheelsLine: number): { known: KnownWheel[] } | { problem: BoundEvidence }
/// ```
pub fn read_known_wheels(
    _wheels_1: &[serde_json::Value],
    _wheels_line_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readKnownWheels")
}

/// ```typescript
/// excludeWheels(known: KnownWheel[], lines: BlockLines, wheelsLine: number): BoundEvidence
/// ```
pub fn exclude_wheels(
    _known_1: &[serde_json::Value],
    _lines_2: &serde_json::Value,
    _wheels_line_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "excludeWheels")
}

/// ```typescript
/// callback_264_38(bound)
/// ```
pub fn exclude_wheels_callback_264_38(
    _bound_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_38")
}

/// ```typescript
/// callback_265_33(bound)
/// ```
pub fn exclude_wheels_callback_265_33(
    _bound_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_265_33")
}

/// ```typescript
/// evaluateWheels(record: UnknownRecord, lines: BlockLines, target: PythonTarget | undefined): BoundEvidence | undefined
/// ```
pub fn evaluate_wheels(
    _record_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _target_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "evaluateWheels")
}

/// ```typescript
/// callback_281_23(bound)
/// ```
pub fn evaluate_wheels_callback_281_23(
    _bound_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_281_23")
}

/// ```typescript
/// evaluateEntry(record: UnknownRecord, lines: BlockLines, target: PythonTarget | undefined): BoundEvidence
/// ```
pub fn evaluate_entry(
    _record_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _target_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateEntry")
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
/// textField(value: unknown): string | undefined
/// ```
pub fn text_field(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textField")
}

/// ```typescript
/// lockEvidence(value: string): UpgradeIssue["evidence"]
/// ```
pub fn lock_evidence(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lockEvidence")
}

/// ```typescript
/// parseLock(path: string, contents: string, field: string): ParsedLock
/// ```
pub fn parse_lock(
    _path_1: &str,
    _contents_2: &str,
    _field_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseLock")
}

/// ```typescript
/// projectIssue(path: string, field: string, wording: string, requirement: string, line: number | undefined, version: string): UpgradeIssue | undefined
/// ```
pub fn project_issue(
    _path_1: &str,
    _field_2: &str,
    _wording_3: &str,
    _requirement_4: &str,
    _line_5: Option<f64>,
    _version_6: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "projectIssue")
}

/// ```typescript
/// unnamedBlock(): BlockLines
/// ```
pub fn unnamed_block() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unnamedBlock")
}

/// ```typescript
/// uvEntries(packages: unknown[], blocks: BlockLines[]): Map<string, UvEntry[]>
/// ```
pub fn uv_entries(
    _packages_1: &[serde_json::Value],
    _blocks_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "uvEntries")
}

/// ```typescript
/// exclusionReason(subject: string, value: string, version: string): string
/// ```
pub fn exclusion_reason(
    _subject_1: &str,
    _value_2: &str,
    _version_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "exclusionReason")
}

/// ```typescript
/// allowingVerdict(verdict: BoundVerdict): boolean
/// ```
pub fn allowing_verdict(_verdict_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "allowingVerdict")
}

/// ```typescript
/// uvPackageIssue(name: string, group: UvEntry[], target: UpgradeTarget): UpgradeIssue | undefined
/// ```
pub fn uv_package_issue(
    _name_1: &str,
    _group_2: &[serde_json::Value],
    _target_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "uvPackageIssue")
}

/// ```typescript
/// callback_421_30(entry)
/// ```
pub fn uv_package_issue_callback_421_30(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_421_30")
}

/// ```typescript
/// callback_422_21(verdict)
/// ```
pub fn uv_package_issue_callback_422_21(
    _verdict_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_422_21")
}

/// ```typescript
/// callback_425_33(verdict)
/// ```
pub fn uv_package_issue_callback_425_33(
    _verdict_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_425_33")
}

/// ```typescript
/// callback_435_35(verdict)
/// ```
pub fn uv_package_issue_callback_435_35(
    _verdict_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_435_35")
}

/// ```typescript
/// analyzeUvLock(root: string, target: UpgradeTarget, issues: UpgradeIssue[]): Promise<void>
/// ```
pub fn analyze_uv_lock(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _issues_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "analyzeUvLock")
}

/// ```typescript
/// pdmPackageIssue(value: unknown, line: number | undefined, version: string): UpgradeIssue | undefined
/// ```
pub fn pdm_package_issue(
    _value_1: &serde_json::Value,
    _line_2: Option<f64>,
    _version_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pdmPackageIssue")
}

/// ```typescript
/// callback_503_28(group)
/// ```
pub fn pdm_package_issue_callback_503_28(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_503_28")
}

/// ```typescript
/// analyzePdmLock(root: string, target: UpgradeTarget, issues: UpgradeIssue[]): Promise<void>
/// ```
pub fn analyze_pdm_lock(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _issues_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "analyzePdmLock")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn uv_pdm_lock_analyzer_applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn uv_pdm_lock_analyzer_analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

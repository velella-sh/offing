//! Scaffold for `src/detectors/python/index.ts`.

const SOURCE: &str = "src/detectors/python/index.ts";

/// ```typescript
/// versionPair(value: string): [major: number, minor: number] | undefined
/// ```
pub fn version_pair(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "versionPair")
}

/// ```typescript
/// unsupportedVersion(value: string, maximumVersion: string): [major: number, minor: number] | undefined
/// ```
pub fn unsupported_version(
    _value_1: &str,
    _maximum_version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "unsupportedVersion")
}

/// ```typescript
/// callback_42_10(match)
/// ```
pub fn unsupported_version_callback_42_10(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_10")
}

/// ```typescript
/// callback_45_13(pair): pair is readonly [number, number]
/// ```
pub fn unsupported_version_callback_45_13(_pair_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_45_13")
}

/// ```typescript
/// callback_47_22(left, right)
/// ```
pub fn unsupported_version_callback_47_22(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_22")
}

/// ```typescript
/// staysOnScheduledLine(declaration: { kind: string; value: string }, line: [number, number]): boolean
/// ```
pub fn stays_on_scheduled_line(
    _declaration_1: &serde_json::Value,
    _line_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "staysOnScheduledLine")
}

/// ```typescript
/// versionMatches(rule: PythonPackageRule, version: string): boolean
/// ```
pub fn version_matches(_rule_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "versionMatches")
}

/// ```typescript
/// coversDependency(rule: PythonPackageRule, project: ProjectScan): boolean
/// ```
pub fn covers_dependency(
    _rule_1: &serde_json::Value,
    _project_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversDependency")
}

/// ```typescript
/// callback_89_29(version)
/// ```
pub fn covers_dependency_callback_89_29(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_29")
}

/// ```typescript
/// sortedRuntimeRules(rules: readonly PythonRule[]): PythonRuntimeRule[]
/// ```
pub fn sorted_runtime_rules(
    _rules_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortedRuntimeRules")
}

/// ```typescript
/// callback_99_13(rule): rule is PythonRuntimeRule
/// ```
pub fn sorted_runtime_rules_callback_99_13(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_99_13")
}

/// ```typescript
/// callback_100_11(left, right)
/// ```
pub fn sorted_runtime_rules_callback_100_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_11")
}

/// ```typescript
/// coveredVersion(declaration: Declaration, rule: PythonRuntimeRule): number[] | undefined
/// ```
pub fn covered_version(
    _declaration_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
) -> crate::StubResult<Option<Vec<f64>>> {
    crate::stub(SOURCE, "coveredVersion")
}

/// ```typescript
/// cellNote(notebook: NotebookLocation | undefined): string
/// ```
pub fn cell_note(_notebook_1: Option<&serde_json::Value>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cellNote")
}

/// ```typescript
/// pointerOf(notebook: NotebookLocation | undefined): { jsonPointer?: string }
/// ```
pub fn pointer_of(_notebook_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pointerOf")
}

/// ```typescript
/// runtimeFinding(root: string, declaration: Declaration, rule: PythonRuntimeRule, version: number[]): DetectorFinding
/// ```
pub fn runtime_finding(
    _root_1: &str,
    _declaration_2: &serde_json::Value,
    _rule_3: &serde_json::Value,
    _version_4: &[f64],
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "runtimeFinding")
}

/// ```typescript
/// runtimeFindings(root: string, rules: readonly PythonRule[], projects: ProjectScan[]): DetectorFinding[]
/// ```
pub fn runtime_findings(
    _root_1: &str,
    _rules_2: &[serde_json::Value],
    _projects_3: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "runtimeFindings")
}

/// ```typescript
/// callback_160_46(project)
/// ```
pub fn runtime_findings_callback_160_46(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_46")
}

/// ```typescript
/// packageFinding(root: string, rule: PythonPackageRule, dependency: DirectDependency, resolved: string[], owned: SourceUsage[]): DetectorFinding
/// ```
pub fn package_finding(
    _root_1: &str,
    _rule_2: &serde_json::Value,
    _dependency_3: &serde_json::Value,
    _resolved_4: &[String],
    _owned_5: &[crate::types::SourceUsage],
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "packageFinding")
}

/// ```typescript
/// packageFindings(root: string, rules: readonly PythonRule[], projects: ProjectScan[], notebooks: NotebookScan[]): Promise<DetectorFinding[]>
/// ```
pub fn package_findings(
    _root_1: &str,
    _rules_2: &[serde_json::Value],
    _projects_3: &[serde_json::Value],
    _notebooks_4: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "packageFindings")
}

/// ```typescript
/// callback_205_49(notebook)
/// ```
pub fn package_findings_callback_205_49(
    _notebook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_49")
}

/// ```typescript
/// callback_207_5(rule): rule is PythonPackageRule
/// ```
pub fn package_findings_callback_207_5(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_207_5")
}

/// ```typescript
/// callback_210_9(project)
/// ```
pub fn package_findings_callback_207_5_callback_210_9(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_210_9")
}

/// ```typescript
/// callback_213_45(rule)
/// ```
pub fn package_findings_callback_213_45(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_45")
}

/// ```typescript
/// callback_215_44(analysis)
/// ```
pub fn package_findings_callback_215_44(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_215_44")
}

/// ```typescript
/// callback_218_43(project)
/// ```
pub fn package_findings_callback_218_43(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_43")
}

/// ```typescript
/// callback_231_22(usage)
/// ```
pub fn package_findings_callback_231_22(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_22")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn python_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn python_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_288_80(notebook)
/// ```
pub fn python_detector_analyze_callback_288_80(
    _notebook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_80")
}

//! Scaffold for `src/upgrade/target-lifecycle.ts`.

const SOURCE: &str = "src/upgrade/target-lifecycle.ts";

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// normalizePin(value: string): string | undefined
/// ```
pub fn normalize_pin(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "normalizePin")
}

/// ```typescript
/// targetPrecision(version: string): number
/// ```
pub fn target_precision(_version_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "targetPrecision")
}

/// ```typescript
/// pinDiffersFromTarget(pin: RuntimePin, target: UpgradeTarget): boolean
/// ```
pub fn pin_differs_from_target(
    _pin_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "pinDiffersFromTarget")
}

/// ```typescript
/// firstVersionLine(contents: string): { value: string; line: number; normalized: string } | undefined
/// ```
pub fn first_version_line(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstVersionLine")
}

/// ```typescript
/// toolVersionPins(contents: string, markAmbiguous = false): RuntimePin[]
/// ```
pub fn tool_version_pins(
    _contents_1: &str,
    _mark_ambiguous_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "toolVersionPins")
}

/// ```typescript
/// callback_149_39(candidate)
/// ```
pub fn tool_version_pins_callback_149_39(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_39")
}

/// ```typescript
/// imagePin(reference: string, line: number, path: string): RuntimePin | undefined
/// ```
pub fn image_pin(
    _reference_1: &str,
    _line_2: f64,
    _path_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "imagePin")
}

/// ```typescript
/// dockerfilePathTree(root: string): Promise<string[]>
/// ```
pub fn dockerfile_path_tree(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "dockerfilePathTree")
}

/// ```typescript
/// walk(directory: string, relativeDirectory: string, depth: number): Promise<void>
/// ```
pub fn dockerfile_path_tree_walk(
    _directory_1: &str,
    _relative_directory_2: &str,
    _depth_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_222_38(left, right)
/// ```
pub fn dockerfile_path_tree_walk_callback_222_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_38")
}

/// ```typescript
/// dockerfilePins(root: string): Promise<RuntimePin[]>
/// ```
pub fn dockerfile_pins(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dockerfilePins")
}

/// ```typescript
/// scalarText(node: Scalar): string | undefined
/// ```
pub fn scalar_text(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scalarText")
}

/// ```typescript
/// setupAction(uses: unknown): { runtime: string; suffix: string } | undefined
/// ```
pub fn setup_action(_uses_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "setupAction")
}

/// ```typescript
/// versionPin(runtime: string, field: string, path: string, entry: unknown, lineAt: (node: Scalar) => number): RuntimePin | undefined
/// ```
pub fn version_pin(
    _runtime_1: &str,
    _field_2: &str,
    _path_3: &str,
    _entry_4: &serde_json::Value,
    _line_at_5: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "versionPin")
}

/// ```typescript
/// stepPins(step: YAMLMap, path: string, lineAt: (node: Scalar) => number): RuntimePin[]
/// ```
pub fn step_pins(
    _step_1: &serde_json::Value,
    _path_2: &str,
    _line_at_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepPins")
}

/// ```typescript
/// workflowPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn workflow_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowPins")
}

/// ```typescript
/// lineAt(node: Scalar): number
/// ```
pub fn workflow_pins_line_at(_node_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// workflowFilePins(root: string): Promise<RuntimePin[]>
/// ```
pub fn workflow_file_pins(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowFilePins")
}

/// ```typescript
/// callback_337_49(name)
/// ```
pub fn workflow_file_pins_callback_337_49(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_49")
}

/// ```typescript
/// parserPins(path: string, runtime: string, contents: string | undefined, parse: (contents: string) => readonly { value: string; line: number }[]): RuntimePin[]
/// ```
pub fn parser_pins(
    _path_1: &str,
    _runtime_2: &str,
    _contents_3: Option<&str>,
    _parse_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parserPins")
}

/// ```typescript
/// readRuntimePins(root: string, options: { markAmbiguous?: boolean } = {}): Promise<RuntimePin[]>
/// ```
pub fn read_runtime_pins(
    _root_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readRuntimePins")
}

/// ```typescript
/// callback_402_5(left, right)
/// ```
pub fn read_runtime_pins_callback_402_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_402_5")
}

/// ```typescript
/// primaryFinding(runtime: string, findings: readonly LookupFinding[]): LookupFinding | undefined
/// ```
pub fn primary_finding(
    _runtime_1: &str,
    _findings_2: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "primaryFinding")
}

/// ```typescript
/// callback_432_31(finding)
/// ```
pub fn primary_finding_callback_432_31(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_432_31")
}

/// ```typescript
/// callback_434_30(candidate)
/// ```
pub fn primary_finding_callback_434_30(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_434_30")
}

/// ```typescript
/// targetLifecycleIssue(target: UpgradeTarget, findings: readonly LookupFinding[], today: string, soonEnding?: boolean): UpgradeIssue | undefined
/// ```
pub fn target_lifecycle_issue(
    _target_1: &serde_json::Value,
    _findings_2: &[serde_json::Value],
    _today_3: &str,
    _soon_ending_4: Option<bool>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "targetLifecycleIssue")
}

/// ```typescript
/// pinIssues(pins: readonly RuntimePin[], target: UpgradeTarget): UpgradeIssue[]
/// ```
pub fn pin_issues(
    _pins_1: &[serde_json::Value],
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pinIssues")
}

/// ```typescript
/// callback_486_13(pin)
/// ```
pub fn pin_issues_callback_486_13(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_486_13")
}

/// ```typescript
/// callback_487_10(pin)
/// ```
pub fn pin_issues_callback_487_10(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_487_10")
}

/// ```typescript
/// analyzeTargetLifecycle(root: string, target: UpgradeTarget, today: string): Promise<UpgradeIssue[]>
/// ```
pub fn analyze_target_lifecycle(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _today_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeTargetLifecycle")
}

/// ```typescript
/// callback_505_53(pin)
/// ```
pub fn analyze_target_lifecycle_callback_505_53(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_505_53")
}

/// ```typescript
/// today(): string
/// ```
pub fn today() -> crate::StubResult<String> {
    crate::stub(SOURCE, "today")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn target_lifecycle_analyzer_applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget, asOf = today()): Promise<UpgradeIssue[]>
/// ```
pub fn target_lifecycle_analyzer_analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _as_of_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

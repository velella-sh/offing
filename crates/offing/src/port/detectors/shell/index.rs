//! Scaffold for `src/detectors/shell/index.ts`.

const SOURCE: &str = "src/detectors/shell/index.ts";

/// ```typescript
/// shellFiles(root: string): Promise<string[]>
/// ```
pub fn shell_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "shellFiles")
}

/// ```typescript
/// walk(directory: string, depth: number, inWorkflows: boolean): Promise<void>
/// ```
pub fn shell_files_walk(
    _directory_1: &str,
    _depth_2: f64,
    _in_workflows_3: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_63_38(left, right)
/// ```
pub fn shell_files_walk_callback_63_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_38")
}

/// ```typescript
/// callback_74_47(extension)
/// ```
pub fn shell_files_walk_callback_74_47(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_47")
}

/// ```typescript
/// callback_75_66(extension)
/// ```
pub fn shell_files_walk_callback_75_66(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_66")
}

/// ```typescript
/// classify(path: string): "script" | "workflow"
/// ```
pub fn classify(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "classify")
}

/// ```typescript
/// callback_85_33(extension)
/// ```
pub fn classify_callback_85_33(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_33")
}

/// ```typescript
/// powershellRules(rules: readonly RegistryV2Rule[]): RegistryV2Rule[]
/// ```
pub fn powershell_rules(
    _rules_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "powershellRules")
}

/// ```typescript
/// callback_89_23(rule)
/// ```
pub fn powershell_rules_callback_89_23(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_23")
}

/// ```typescript
/// containsAll(rule: RegistryV2Rule, versions: readonly string[]): boolean
/// ```
pub fn contains_all(
    _rule_1: &serde_json::Value,
    _versions_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "containsAll")
}

/// ```typescript
/// callback_100_27(version)
/// ```
pub fn contains_all_callback_100_27(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_27")
}

/// ```typescript
/// ruleForDeclared(rules: readonly RegistryV2Rule[], value: string): RegistryV2Rule | undefined
/// ```
pub fn rule_for_declared(
    _rules_1: &[serde_json::Value],
    _value_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForDeclared")
}

/// ```typescript
/// callback_113_21(rule)
/// ```
pub fn rule_for_declared_callback_113_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_21")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/shell.json")).rules)
/// ```
pub fn shell_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_127_67()
/// ```
pub fn shell_detector_new_callback_127_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn shell_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn shell_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// report(rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn shell_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "report")
}

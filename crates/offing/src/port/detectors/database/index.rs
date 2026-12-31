//! Scaffold for `src/detectors/database/index.ts`.

const SOURCE: &str = "src/detectors/database/index.ts";

/// ```typescript
/// databaseFiles(root: string): Promise<string[]>
/// ```
pub fn database_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "databaseFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn database_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_81_38(left, right)
/// ```
pub fn database_files_walk_callback_81_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_38")
}

/// ```typescript
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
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
/// callback_113_27(version)
/// ```
pub fn contains_all_callback_113_27(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_27")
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
/// callback_126_21(rule)
/// ```
pub fn rule_for_declared_callback_126_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_21")
}

/// ```typescript
/// purlFor(product: string): string | undefined
/// ```
pub fn purl_for(_product_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "purlFor")
}

/// ```typescript
/// reportCompose(contents: string, path: string, byPurl: Map<string, RegistryV2Rule[]>, report: Report): void
/// ```
pub fn report_compose(
    _contents_1: &str,
    _path_2: &str,
    _by_purl_3: &serde_json::Value,
    _report_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportCompose")
}

/// ```typescript
/// reportTerraform(contents: string, path: string, byPurl: Map<string, RegistryV2Rule[]>, report: Report, unclassified: Omit<UnclassifiedReference, "detector">[]): void
/// ```
pub fn report_terraform(
    _contents_1: &str,
    _path_2: &str,
    _by_purl_3: &serde_json::Value,
    _report_4: &serde_json::Value,
    _unclassified_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportTerraform")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/database.json")).rules)
/// ```
pub fn database_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_186_67()
/// ```
pub fn database_detector_new_callback_186_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_186_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn database_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn database_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// report(rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn database_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// callback_219_23(left, right)
/// ```
pub fn database_detector_analyze_callback_219_23(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_23")
}

//! Scaffold for `src/detectors/java/index.ts`.

const SOURCE: &str = "src/detectors/java/index.ts";

/// ```typescript
/// candidateFiles(root: string): Promise<string[]>
/// ```
pub fn candidate_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "candidateFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn candidate_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_91_38(left, right)
/// ```
pub fn candidate_files_walk_callback_91_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_38")
}

/// ```typescript
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
}

/// ```typescript
/// matches(rule: RegistryV2Rule, version: string): boolean
/// ```
pub fn matches(_rule_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// readJavaFile(file: string): Promise<string | undefined>
/// ```
pub fn read_java_file(_file_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readJavaFile")
}

/// ```typescript
/// mergeCatalogs(indexes: readonly CatalogIndex[]): CatalogIndex | undefined
/// ```
pub fn merge_catalogs(
    _indexes_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "mergeCatalogs")
}

/// ```typescript
/// collectDeclarations(root: string, unclassified: Array<Omit<UnclassifiedReference, "detector">>): Promise<Located[]>
/// ```
pub fn collect_declarations(
    _root_1: &str,
    _unclassified_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectDeclarations")
}

/// ```typescript
/// callback_172_7(pin: { value: string; line: number })
/// ```
pub fn collect_declarations_callback_172_7(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_7")
}

/// ```typescript
/// judgeDeclaration(rules: ReadonlyMap<string, RegistryV2Rule[]>, declaration: LocatedDeclaration): Verdict | undefined
/// ```
pub fn judge_declaration(
    _rules_1: &serde_json::Value,
    _declaration_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "judgeDeclaration")
}

/// ```typescript
/// callback_214_50()
/// ```
pub fn judge_declaration_callback_214_50() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_214_50")
}

/// ```typescript
/// callback_214_67(rule)
/// ```
pub fn judge_declaration_callback_214_67(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_214_67")
}

/// ```typescript
/// severityOf(rule)
/// ```
pub fn judge_declaration_severity_of(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "severityOf")
}

/// ```typescript
/// severityOf(rule)
/// ```
pub fn judge_declaration_severity_of_2(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "severityOf")
}

/// ```typescript
/// attachUsage(root: string, findings: readonly DetectorFinding[], withUsage: ReadonlyArray<{ id: string; rule: RegistryV2Rule }>): Promise<void>
/// ```
pub fn attach_usage(
    _root_1: &str,
    _findings_2: &[crate::types::DetectorFinding],
    _with_usage_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "attachUsage")
}

/// ```typescript
/// callback_258_23(item)
/// ```
pub fn attach_usage_callback_258_23(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_23")
}

/// ```typescript
/// callback_260_11(analysis)
/// ```
pub fn attach_usage_callback_260_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_260_11")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/java.json")).rules)
/// ```
pub fn java_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_288_67()
/// ```
pub fn java_detector_new_callback_288_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn java_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn java_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_301_63(rule)
/// ```
pub fn java_detector_analyze_callback_301_63(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_63")
}

/// ```typescript
/// callback_323_46(item)
/// ```
pub fn java_detector_analyze_callback_323_46(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_323_46")
}

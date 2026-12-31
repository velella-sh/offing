//! Scaffold for `src/detectors/dart/index.ts`.

const SOURCE: &str = "src/detectors/dart/index.ts";

/// ```typescript
/// dartFiles(root: string): Promise<string[]>
/// ```
pub fn dart_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "dartFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn dart_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_76_38(left, right)
/// ```
pub fn dart_files_walk_callback_76_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_38")
}

/// ```typescript
/// packagePurl(name: string): string
/// ```
pub fn package_purl(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "packagePurl")
}

/// ```typescript
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
}

/// ```typescript
/// firstMatchingRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined
/// ```
pub fn first_matching_rule(
    _rules_1: &[serde_json::Value],
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstMatchingRule")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// endOfLifeCeiling(runtimeRules: readonly RegistryV2Rule[], constraint: string): RegistryV2Rule | undefined
/// ```
pub fn end_of_life_ceiling(
    _runtime_rules_1: &[serde_json::Value],
    _constraint_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "endOfLifeCeiling")
}

/// ```typescript
/// callback_142_29(line)
/// ```
pub fn end_of_life_ceiling_callback_142_29(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_29")
}

/// ```typescript
/// callback_143_20(rule)
/// ```
pub fn end_of_life_ceiling_callback_143_20(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_20")
}

/// ```typescript
/// ruleForDeclared(rules: readonly RegistryV2Rule[], value: string, options: { sdkConstraint?: boolean } = {}): RegistryV2Rule | undefined
/// ```
pub fn rule_for_declared(
    _rules_1: &[serde_json::Value],
    _value_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForDeclared")
}

/// ```typescript
/// readManifest(file: string): Promise<string | undefined>
/// ```
pub fn read_manifest(_file_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// reportFvmPin(path: string, name: string, contents: string, byPurl: Map<string, RegistryV2Rule[]>, report: ReportFinding): void
/// ```
pub fn report_fvm_pin(
    _path_1: &str,
    _name_2: &str,
    _contents_3: &str,
    _by_purl_4: &serde_json::Value,
    _report_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportFvmPin")
}

/// ```typescript
/// reportDeclaration(declaration: DartDeclaration, path: string, byPurl: Map<string, RegistryV2Rule[]>, report: ReportFinding): void
/// ```
pub fn report_declaration(
    _declaration_1: &serde_json::Value,
    _path_2: &str,
    _by_purl_3: &serde_json::Value,
    _report_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportDeclaration")
}

/// ```typescript
/// applyUsage(context: DetectorContext, findings: DetectorFinding[], usageContracts: Array<{ id: string; rule: RegistryV2Rule }>): Promise<Array<DetectorAnalysis["unclassified"][number]>>
/// ```
pub fn apply_usage(
    _context_1: &crate::types::DetectorContext,
    _findings_2: &[crate::types::DetectorFinding],
    _usage_contracts_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "applyUsage")
}

/// ```typescript
/// callback_237_28({ id, rule })
/// ```
pub fn apply_usage_callback_237_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_237_28")
}

/// ```typescript
/// callback_239_11(analysis)
/// ```
pub fn apply_usage_callback_239_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_11")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/dart.json")).rules)
/// ```
pub fn dart_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_267_67()
/// ```
pub fn dart_detector_new_callback_267_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn dart_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn dart_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// report(rule, path, line, summary)
/// ```
pub fn dart_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _line_3: &serde_json::Value,
    _summary_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// callback_316_19(left, right)
/// ```
pub fn dart_detector_analyze_callback_316_19(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_316_19")
}

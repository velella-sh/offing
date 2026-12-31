//! Scaffold for `src/detectors/php/index.ts`.

const SOURCE: &str = "src/detectors/php/index.ts";

/// ```typescript
/// callback_72_5({ value, line }: { value: string; line: number })
/// ```
pub fn callback_72_5(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_5")
}

/// ```typescript
/// isDeclarationFile(directory: string, name: string, plugin: boolean, vendored: boolean): boolean
/// ```
pub fn is_declaration_file(
    _directory_1: &str,
    _name_2: &str,
    _plugin_3: bool,
    _vendored_4: bool,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDeclarationFile")
}

/// ```typescript
/// phpFiles(root: string): Promise<string[]>
/// ```
pub fn php_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "phpFiles")
}

/// ```typescript
/// walk(directory: string, depth: number, vendored: boolean): Promise<void>
/// ```
pub fn php_files_walk(
    _directory_1: &str,
    _depth_2: f64,
    _vendored_3: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_108_48(e)
/// ```
pub fn php_files_walk_callback_108_48(
    _e_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_48")
}

/// ```typescript
/// callback_109_38(left, right)
/// ```
pub fn php_files_walk_callback_109_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_38")
}

/// ```typescript
/// runtimeVersion(value: string): string
/// ```
pub fn runtime_version(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runtimeVersion")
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
/// reportFinding(state: ScanState, rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn report_finding(
    _state_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _path_3: &str,
    _line_4: f64,
    _summary_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportFinding")
}

/// ```typescript
/// indexRules(rules: RuleList): {
///   runtimeRules: RuleList;
///   packageRules: Map<string, RegistryV2Rule[]>;
///   wordpressRules: RuleList;
///   magentoRules: RuleList;
/// }
/// ```
pub fn index_rules(_rules_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexRules")
}

/// ```typescript
/// callback_190_32(rule)
/// ```
pub fn index_rules_callback_190_32(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_32")
}

/// ```typescript
/// callback_192_34(rule)
/// ```
pub fn index_rules_callback_192_34(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_34")
}

/// ```typescript
/// callback_193_32(rule)
/// ```
pub fn index_rules_callback_193_32(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_32")
}

/// ```typescript
/// reportRuntime(state: ScanState, runtimeRules: RuleList, path: string, declaration: { value: string; line: number }, verb: string): void
/// ```
pub fn report_runtime(
    _state_1: &serde_json::Value,
    _runtime_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
    _verb_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportRuntime")
}

/// ```typescript
/// isRetired({ event }: RegistryV2Rule): boolean
/// ```
pub fn is_retired(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRetired")
}

/// ```typescript
/// endOfLifeCeiling(runtimeRules: RuleList, constraint: string): RegistryV2Rule | undefined
/// ```
pub fn end_of_life_ceiling(
    _runtime_rules_1: &serde_json::Value,
    _constraint_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "endOfLifeCeiling")
}

/// ```typescript
/// callback_223_27(line)
/// ```
pub fn end_of_life_ceiling_callback_223_27(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_27")
}

/// ```typescript
/// callback_224_18(rule)
/// ```
pub fn end_of_life_ceiling_callback_224_18(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_224_18")
}

/// ```typescript
/// reportDrupalCore(state: ScanState, packageRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, declaration: { value: string; line: number }, declares: string): void
/// ```
pub fn report_drupal_core(
    _state_1: &serde_json::Value,
    _package_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
    _declares_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportDrupalCore")
}

/// ```typescript
/// reportWordPress(state: ScanState, rules: ReturnType<typeof indexRules>, path: string, { kind, value, line }: WordPressDeclaration): void
/// ```
pub fn report_word_press(
    _state_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
    _path_3: &str,
    _binding_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportWordPress")
}

/// ```typescript
/// reportMagento(state: ScanState, magentoRules: RuleList, path: string, { name, value, line }: { name: string; value: string; line: number }): void
/// ```
pub fn report_magento(
    _state_1: &serde_json::Value,
    _magento_rules_2: &serde_json::Value,
    _path_3: &str,
    _binding_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportMagento")
}

/// ```typescript
/// reportDeclaredPackage(state: ScanState, packageRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, declaration: { name: string; value: string; line: number }): void
/// ```
pub fn report_declared_package(
    _state_1: &serde_json::Value,
    _package_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportDeclaredPackage")
}

/// ```typescript
/// reportResolvedPackage(state: ScanState, packageRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, declaration: { name: string; value: string; line: number }): void
/// ```
pub fn report_resolved_package(
    _state_1: &serde_json::Value,
    _package_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportResolvedPackage")
}

/// ```typescript
/// scanComposerJson(state: ScanState, { runtimeRules, packageRules, magentoRules }: ReturnType<typeof indexRules>, path: string, contents: string): void
/// ```
pub fn scan_composer_json(
    _state_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
    _path_3: &str,
    _contents_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanComposerJson")
}

/// ```typescript
/// scanComposerLock(state: ScanState, { runtimeRules, packageRules, magentoRules }: ReturnType<typeof indexRules>, path: string, contents: string): void
/// ```
pub fn scan_composer_lock(
    _state_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
    _path_3: &str,
    _contents_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanComposerLock")
}

/// ```typescript
/// scanFile(state: ScanState, rules: ReturnType<typeof indexRules>, name: string, path: string, contents: string): void
/// ```
pub fn scan_file(
    _state_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
    _name_3: &str,
    _path_4: &str,
    _contents_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanFile")
}

/// ```typescript
/// attachUsages(root: string, state: ScanState): Promise<DetectorUnclassifiedReference[]>
/// ```
pub fn attach_usages(
    _root_1: &str,
    _state_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorUnclassifiedReference>> {
    crate::stub(SOURCE, "attachUsages")
}

/// ```typescript
/// callback_398_29(item)
/// ```
pub fn attach_usages_callback_398_29(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_398_29")
}

/// ```typescript
/// callback_403_11(analysis)
/// ```
pub fn attach_usages_callback_403_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_403_11")
}

/// ```typescript
/// callback_413_53(reference)
/// ```
pub fn attach_usages_callback_413_53(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_413_53")
}

/// ```typescript
/// compareFindings(left: DetectorFinding, right: DetectorFinding): number
/// ```
pub fn compare_findings(
    _left_1: &crate::types::DetectorFinding,
    _right_2: &crate::types::DetectorFinding,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareFindings")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/php.json")).rules)
/// ```
pub fn php_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_452_67()
/// ```
pub fn php_detector_new_callback_452_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_452_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn php_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn php_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

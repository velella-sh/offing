//! Scaffold for `src/detectors/ruby/index.ts`.

const SOURCE: &str = "src/detectors/ruby/index.ts";

/// ```typescript
/// callback_59_5({ value, line }: { value: string; line: number })
/// ```
pub fn callback_59_5(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_5")
}

/// ```typescript
/// rubyFiles(root: string): Promise<string[]>
/// ```
pub fn ruby_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "rubyFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn ruby_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_75_38(left, right)
/// ```
pub fn ruby_files_walk_callback_75_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_38")
}

/// ```typescript
/// runtimeVersion(value: string): string
/// ```
pub fn runtime_version(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runtimeVersion")
}

/// ```typescript
/// displayRuntimeVersion(value: string): string
/// ```
pub fn display_runtime_version(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "displayRuntimeVersion")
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
///   gemRules: Map<string, RegistryV2Rule[]>;
/// }
/// ```
pub fn index_rules(_rules_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexRules")
}

/// ```typescript
/// callback_154_32(rule)
/// ```
pub fn index_rules_callback_154_32(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_32")
}

/// ```typescript
/// endOfLifeCeiling(runtimeRules: RuleList, requirement: string): RegistryV2Rule | undefined
/// ```
pub fn end_of_life_ceiling(
    _runtime_rules_1: &serde_json::Value,
    _requirement_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "endOfLifeCeiling")
}

/// ```typescript
/// callback_166_27(line)
/// ```
pub fn end_of_life_ceiling_callback_166_27(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_27")
}

/// ```typescript
/// callback_167_18(rule)
/// ```
pub fn end_of_life_ceiling_callback_167_18(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_18")
}

/// ```typescript
/// reportRuntime(state: ScanState, runtimeRules: RuleList, path: string, declaration: Declaration, verb: string): void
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
/// reportDeclaredGem(state: ScanState, gemRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, declaration: { name: string; value: string; line: number }): void
/// ```
pub fn report_declared_gem(
    _state_1: &serde_json::Value,
    _gem_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportDeclaredGem")
}

/// ```typescript
/// reportResolvedGem(state: ScanState, gemRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, declaration: { name: string; value: string; line: number }): void
/// ```
pub fn report_resolved_gem(
    _state_1: &serde_json::Value,
    _gem_rules_2: &serde_json::Value,
    _path_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportResolvedGem")
}

/// ```typescript
/// scanGemfile(state: ScanState, runtimeRules: RuleList, gemRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, contents: string): void
/// ```
pub fn scan_gemfile(
    _state_1: &serde_json::Value,
    _runtime_rules_2: &serde_json::Value,
    _gem_rules_3: &serde_json::Value,
    _path_4: &str,
    _contents_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanGemfile")
}

/// ```typescript
/// scanGemfileLock(state: ScanState, runtimeRules: RuleList, gemRules: ReadonlyMap<string, RegistryV2Rule[]>, path: string, contents: string): void
/// ```
pub fn scan_gemfile_lock(
    _state_1: &serde_json::Value,
    _runtime_rules_2: &serde_json::Value,
    _gem_rules_3: &serde_json::Value,
    _path_4: &str,
    _contents_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanGemfileLock")
}

/// ```typescript
/// scanFile(state: ScanState, runtimeRules: RuleList, gemRules: ReadonlyMap<string, RegistryV2Rule[]>, name: string, path: string, contents: string): void
/// ```
pub fn scan_file(
    _state_1: &serde_json::Value,
    _runtime_rules_2: &serde_json::Value,
    _gem_rules_3: &serde_json::Value,
    _name_4: &str,
    _path_5: &str,
    _contents_6: &str,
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
/// callback_283_29(item)
/// ```
pub fn attach_usages_callback_283_29(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_283_29")
}

/// ```typescript
/// callback_288_11(analysis)
/// ```
pub fn attach_usages_callback_288_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_11")
}

/// ```typescript
/// callback_298_54(reference)
/// ```
pub fn attach_usages_callback_298_54(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_298_54")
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
///       validateRegistryV2(await loadDataFile("registry/ruby.json")).rules)
/// ```
pub fn ruby_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_327_67()
/// ```
pub fn ruby_detector_new_callback_327_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_327_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn ruby_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn ruby_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

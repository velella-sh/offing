//! Scaffold for `src/detectors/go/index.ts`.

const SOURCE: &str = "src/detectors/go/index.ts";

/// ```typescript
/// goFiles(root: string): Promise<string[]>
/// ```
pub fn go_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "goFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn go_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_53_38(left, right)
/// ```
pub fn go_files_walk_callback_53_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_38")
}

/// ```typescript
/// normalizeVersion(value: string): string | undefined
/// ```
pub fn normalize_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "normalizeVersion")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/go.json")).rules)
/// ```
pub fn go_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_80_67()
/// ```
pub fn go_detector_new_callback_80_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn go_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn go_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_92_54(rule)
/// ```
pub fn go_detector_analyze_callback_92_54(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_54")
}

/// ```typescript
/// callback_93_42(rule)
/// ```
pub fn go_detector_analyze_callback_93_42(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_42")
}

/// ```typescript
/// callback_94_41(rule)
/// ```
pub fn go_detector_analyze_callback_94_41(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_41")
}

/// ```typescript
/// callback_119_21(item)
/// ```
pub fn go_detector_analyze_callback_119_21(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_21")
}

/// ```typescript
/// callback_120_18(item)
/// ```
pub fn go_detector_analyze_callback_120_18(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_18")
}

/// ```typescript
/// callback_122_13(analysis)
/// ```
pub fn go_detector_analyze_callback_122_13(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_13")
}

/// ```typescript
/// judgeDeclarations(path: string, declarations: ReturnType<typeof parseGoMod>, moduleRules: readonly RegistryV2Rule[], runtimeRules: readonly RegistryV2Rule[]): { findings: DetectorFinding[]; matched: MatchedModule[]; unclassified: Omit<UnclassifiedReference, "detector">[] }
/// ```
pub fn judge_declarations(
    _path_1: &str,
    _declarations_2: &serde_json::Value,
    _module_rules_3: &[serde_json::Value],
    _runtime_rules_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeDeclarations")
}

/// ```typescript
/// callback_173_36(item)
/// ```
pub fn judge_declarations_callback_173_36(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_36")
}

/// ```typescript
/// matchModule(rules: readonly RegistryV2Rule[], module: string, version: string): RegistryV2Rule | undefined
/// ```
pub fn match_module(
    _rules_1: &[serde_json::Value],
    _module_2: &str,
    _version_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matchModule")
}

/// ```typescript
/// callback_193_23(item)
/// ```
pub fn match_module_callback_193_23(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_23")
}

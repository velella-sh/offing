//! Scaffold for `src/detectors/android/index.ts`.

const SOURCE: &str = "src/detectors/android/index.ts";

/// ```typescript
/// androidGeneric(name: string): string
/// ```
pub fn android_generic(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "androidGeneric")
}

/// ```typescript
/// androidFiles(root: string): Promise<string[]>
/// ```
pub fn android_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "androidFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn android_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_99_38(left, right)
/// ```
pub fn android_files_walk_callback_99_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_38")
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
/// candidatesFromBuildGradle(path: string, contents: string): Candidate[]
/// ```
pub fn candidates_from_build_gradle(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidatesFromBuildGradle")
}

/// ```typescript
/// candidatesFromSettingsGradle(path: string, contents: string): Candidate[]
/// ```
pub fn candidates_from_settings_gradle(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidatesFromSettingsGradle")
}

/// ```typescript
/// callback_186_51(declaration)
/// ```
pub fn candidates_from_settings_gradle_callback_186_51(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_186_51")
}

/// ```typescript
/// candidatesFromVersionCatalog(path: string, contents: string): Candidate[]
/// ```
pub fn candidates_from_version_catalog(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidatesFromVersionCatalog")
}

/// ```typescript
/// callback_202_53(declaration)
/// ```
pub fn candidates_from_version_catalog_callback_202_53(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_53")
}

/// ```typescript
/// candidatesFromFile(path: string, name: string, contents: string): Candidate[]
/// ```
pub fn candidates_from_file(
    _path_1: &str,
    _name_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidatesFromFile")
}

/// ```typescript
/// collectCandidates(root: string): Promise<Candidate[]>
/// ```
pub fn collect_candidates(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectCandidates")
}

/// ```typescript
/// matchCandidates(candidates: readonly Candidate[], byPurl: Map<string, RegistryV2Rule[]>): {
///   findings: DetectorFinding[];
///   unclassified: Omit<UnclassifiedReference, "detector">[];
///   withUsage: Array<{ id: string; rule: RegistryV2Rule }>;
/// }
/// ```
pub fn match_candidates(
    _candidates_1: &[serde_json::Value],
    _by_purl_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchCandidates")
}

/// ```typescript
/// attachSourceUsage(root: string, findings: DetectorFinding[], withUsage: Array<{ id: string; rule: RegistryV2Rule }>): Promise<void>
/// ```
pub fn attach_source_usage(
    _root_1: &str,
    _findings_2: &[crate::types::DetectorFinding],
    _with_usage_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "attachSourceUsage")
}

/// ```typescript
/// callback_289_35(item)
/// ```
pub fn attach_source_usage_callback_289_35(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_289_35")
}

/// ```typescript
/// callback_291_53(analysis)
/// ```
pub fn attach_source_usage_callback_291_53(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_291_53")
}

/// ```typescript
/// sortFindings(findings: DetectorFinding[]): void
/// ```
pub fn sort_findings(_findings_1: &[crate::types::DetectorFinding]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "sortFindings")
}

/// ```typescript
/// callback_300_17(left, right)
/// ```
pub fn sort_findings_callback_300_17(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_300_17")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/android.json")).rules)
/// ```
pub fn android_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_317_67()
/// ```
pub fn android_detector_new_callback_317_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn android_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn android_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

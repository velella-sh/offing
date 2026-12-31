//! Scaffold for `src/detectors/rust/index.ts`.

const SOURCE: &str = "src/detectors/rust/index.ts";

/// ```typescript
/// rustFiles(root: string): Promise<string[]>
/// ```
pub fn rust_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "rustFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn rust_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_58_38(left, right)
/// ```
pub fn rust_files_walk_callback_58_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_38")
}

/// ```typescript
/// releaseVersion(channel: string): string | undefined
/// ```
pub fn release_version(_channel_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "releaseVersion")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// pushFinding(findings: DetectorFinding[], rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding
/// ```
pub fn push_finding(
    _findings_1: &[crate::types::DetectorFinding],
    _rule_2: &serde_json::Value,
    _path_3: &str,
    _line_4: f64,
    _summary_5: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "pushFinding")
}

/// ```typescript
/// indexCrateRules(rules: readonly RegistryV2Rule[]): CrateRules
/// ```
pub fn index_crate_rules(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexCrateRules")
}

/// ```typescript
/// abandonedSummary(path: string, dependency: CargoDependencyDeclaration, rule: RegistryV2Rule): string
/// ```
pub fn abandoned_summary(
    _path_1: &str,
    _dependency_2: &serde_json::Value,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "abandonedSummary")
}

/// ```typescript
/// scanManifest(state: ScanState, crateRules: CrateRules, path: string, contents: string): void
/// ```
pub fn scan_manifest(
    _state_1: &serde_json::Value,
    _crate_rules_2: &serde_json::Value,
    _path_3: &str,
    _contents_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanManifest")
}

/// ```typescript
/// callback_154_5(declaration): declaration is CargoDependencyDeclaration
/// ```
pub fn scan_manifest_callback_154_5(_declaration_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_154_5")
}

/// ```typescript
/// scanToolchain(state: ScanState, toolchainRules: RegistryV2Rule[], path: string, contents: string): void
/// ```
pub fn scan_toolchain(
    _state_1: &serde_json::Value,
    _toolchain_rules_2: &[serde_json::Value],
    _path_3: &str,
    _contents_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanToolchain")
}

/// ```typescript
/// callback_185_38(item)
/// ```
pub fn scan_toolchain_callback_185_38(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_38")
}

/// ```typescript
/// scanFile(state: ScanState, crateRules: CrateRules, toolchainRules: RegistryV2Rule[], name: string, path: string, contents: string): void
/// ```
pub fn scan_file(
    _state_1: &serde_json::Value,
    _crate_rules_2: &serde_json::Value,
    _toolchain_rules_3: &[serde_json::Value],
    _name_4: &str,
    _path_5: &str,
    _contents_6: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanFile")
}

/// ```typescript
/// declaredCrates(manifests: readonly ManifestRecord[], lockDirectory: string): Set<string>
/// ```
pub fn declared_crates(
    _manifests_1: &[serde_json::Value],
    _lock_directory_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declaredCrates")
}

/// ```typescript
/// callback_221_9(manifest)
/// ```
pub fn declared_crates_callback_221_9(
    _manifest_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_9")
}

/// ```typescript
/// callback_226_16(manifest)
/// ```
pub fn declared_crates_callback_226_16(
    _manifest_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_16")
}

/// ```typescript
/// callback_226_56(dependency)
/// ```
pub fn declared_crates_callback_226_16_callback_226_56(
    _dependency_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_56")
}

/// ```typescript
/// reportYanked(state: ScanState, crateRules: CrateRules): void
/// ```
pub fn report_yanked(
    _state_1: &serde_json::Value,
    _crate_rules_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportYanked")
}

/// ```typescript
/// reportAbandoned(root: string, state: ScanState): Promise<void>
/// ```
pub fn report_abandoned(_root_1: &str, _state_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportAbandoned")
}

/// ```typescript
/// callback_253_44(item)
/// ```
pub fn report_abandoned_callback_253_44(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_44")
}

/// ```typescript
/// callback_258_23(item)
/// ```
pub fn report_abandoned_callback_258_23(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_23")
}

/// ```typescript
/// callback_263_11(analysis)
/// ```
pub fn report_abandoned_callback_263_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_263_11")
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
///       validateRegistryV2(await loadDataFile("registry/rust.json")).rules)
/// ```
pub fn rust_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_296_67()
/// ```
pub fn rust_detector_new_callback_296_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_296_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn rust_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn rust_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_309_41(rule)
/// ```
pub fn rust_detector_analyze_callback_309_41(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_41")
}

//! Scaffold for `src/detectors/cpp/index.ts`.

const SOURCE: &str = "src/detectors/cpp/index.ts";

/// ```typescript
/// cppFiles(root: string): Promise<string[]>
/// ```
pub fn cpp_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "cppFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn cpp_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_77_38(left, right)
/// ```
pub fn cpp_files_walk_callback_77_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_38")
}

/// ```typescript
/// conanPurl(name: string): string
/// ```
pub fn conan_purl(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "conanPurl")
}

/// ```typescript
/// vcpkgPurl(name: string): string
/// ```
pub fn vcpkg_purl(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "vcpkgPurl")
}

/// ```typescript
/// languageStandardPurl(language: "c" | "cxx"): string
/// ```
pub fn language_standard_purl(_language_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "languageStandardPurl")
}

/// ```typescript
/// compilerPurl(language: "c" | "cxx", compiler: string): string
/// ```
pub fn compiler_purl(_language_1: &str, _compiler_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "compilerPurl")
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
/// firstUniversalRule(rules: readonly RegistryV2Rule[]): RegistryV2Rule | undefined
/// ```
pub fn first_universal_rule(
    _rules_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstUniversalRule")
}

/// ```typescript
/// toFinding(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding
/// ```
pub fn to_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "toFinding")
}

/// ```typescript
/// findingsForCmake(byPurl: Map<string, RegistryV2Rule[]>, path: string, declaration: CmakeDeclaration): DetectorFinding[]
/// ```
pub fn findings_for_cmake(
    _by_purl_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "findingsForCmake")
}

/// ```typescript
/// findingsForConan(byPurl: Map<string, RegistryV2Rule[]>, path: string, declarations: readonly ConanDeclaration[]): DetectorFinding[]
/// ```
pub fn findings_for_conan(
    _by_purl_1: &serde_json::Value,
    _path_2: &str,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "findingsForConan")
}

/// ```typescript
/// findingsForVcpkg(byPurl: Map<string, RegistryV2Rule[]>, path: string, declarations: readonly VcpkgDeclaration[]): DetectorFinding[]
/// ```
pub fn findings_for_vcpkg(
    _by_purl_1: &serde_json::Value,
    _path_2: &str,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "findingsForVcpkg")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/cpp.json")).rules)
/// ```
pub fn cpp_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_284_67()
/// ```
pub fn cpp_detector_new_callback_284_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_284_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn cpp_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn cpp_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_321_19(left, right)
/// ```
pub fn cpp_detector_analyze_callback_321_19(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_321_19")
}

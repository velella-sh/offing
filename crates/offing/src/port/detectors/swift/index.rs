//! Scaffold for `src/detectors/swift/index.ts`.

const SOURCE: &str = "src/detectors/swift/index.ts";

/// ```typescript
/// swiftFiles(root: string): Promise<string[]>
/// ```
pub fn swift_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "swiftFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn swift_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_78_38(left, right)
/// ```
pub fn swift_files_walk_callback_78_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_38")
}

/// ```typescript
/// packageKey(url: string): string | undefined
/// ```
pub fn package_key(_url_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packageKey")
}

/// ```typescript
/// normalizeSwiftKey(value: string): string
/// ```
pub fn normalize_swift_key(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizeSwiftKey")
}

/// ```typescript
/// swiftRuleKey(canonical: string): string | undefined
/// ```
pub fn swift_rule_key(_canonical_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "swiftRuleKey")
}

/// ```typescript
/// displayName(key: string): string
/// ```
pub fn display_name(_key_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "displayName")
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
/// rulesFor(scan: SwiftScan, purl: string): RegistryV2Rule[]
/// ```
pub fn rules_for(
    _scan_1: &serde_json::Value,
    _purl_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rulesFor")
}

/// ```typescript
/// report(scan: SwiftScan, rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn report(
    _scan_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _path_3: &str,
    _line_4: f64,
    _summary_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// reportMatch(scan: SwiftScan, rule: RegistryV2Rule | undefined, path: string, line: number, prefix: string): void
/// ```
pub fn report_match(
    _scan_1: &serde_json::Value,
    _rule_2: Option<&serde_json::Value>,
    _path_3: &str,
    _line_4: f64,
    _prefix_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportMatch")
}

/// ```typescript
/// scanXcodeVersion(scan: SwiftScan, path: string, contents: string): void
/// ```
pub fn scan_xcode_version(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanXcodeVersion")
}

/// ```typescript
/// scanSwiftVersion(scan: SwiftScan, path: string, contents: string): void
/// ```
pub fn scan_swift_version(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanSwiftVersion")
}

/// ```typescript
/// scanPackageSwift(scan: SwiftScan, path: string, contents: string): void
/// ```
pub fn scan_package_swift(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanPackageSwift")
}

/// ```typescript
/// scanPackageDependency(scan: SwiftScan, path: string, declaration: SwiftPackageDependencyDeclaration): void
/// ```
pub fn scan_package_dependency(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanPackageDependency")
}

/// ```typescript
/// scanProjectFile(scan: SwiftScan, path: string, contents: string): void
/// ```
pub fn scan_project_file(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanProjectFile")
}

/// ```typescript
/// scanPackageResolved(scan: SwiftScan, path: string, contents: string): void
/// ```
pub fn scan_package_resolved(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanPackageResolved")
}

/// ```typescript
/// scanFile(scan: SwiftScan, root: string, file: string): Promise<void>
/// ```
pub fn scan_file(
    _scan_1: &serde_json::Value,
    _root_2: &str,
    _file_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanFile")
}

/// ```typescript
/// attachUsages(root: string, scan: SwiftScan): Promise<Array<DetectorAnalysis["unclassified"][number]>>
/// ```
pub fn attach_usages(
    _root_1: &str,
    _scan_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "attachUsages")
}

/// ```typescript
/// callback_301_33({ id, rule })
/// ```
pub fn attach_usages_callback_301_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_33")
}

/// ```typescript
/// callback_303_11(analysis)
/// ```
pub fn attach_usages_callback_303_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_303_11")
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
///       validateRegistryV2(await loadDataFile("registry/swift.json")).rules)
/// ```
pub fn swift_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_337_67()
/// ```
pub fn swift_detector_new_callback_337_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn swift_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn swift_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

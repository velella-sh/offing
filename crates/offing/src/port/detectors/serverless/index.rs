//! Scaffold for `src/detectors/serverless/index.ts`.

const SOURCE: &str = "src/detectors/serverless/index.ts";

/// ```typescript
/// kindOf(name: string): ServerlessFileKind | undefined
/// ```
pub fn kind_of(_name_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "kindOf")
}

/// ```typescript
/// serverlessFiles(root: string): Promise<ServerlessFile[]>
/// ```
pub fn serverless_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "serverlessFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn serverless_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_90_38(left, right)
/// ```
pub fn serverless_files_walk_callback_90_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_38")
}

/// ```typescript
/// parseFile(kind: ServerlessFileKind, path: string, contents: string): Promise<{ declarations: RuntimeDeclaration[]; unknown: Array<{ reference: string; line: number }> }>
/// ```
pub fn parse_file(
    _kind_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFile")
}

/// ```typescript
/// candidatePurls(identifier: string, platform?: RuntimeDeclaration["platform"], stack?: RuntimeDeclaration["stack"]): string[]
/// ```
pub fn candidate_purls(
    _identifier_1: &str,
    _platform_2: Option<&serde_json::Value>,
    _stack_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "candidatePurls")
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
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
}

/// ```typescript
/// findingFor(byPurl: Map<string, RegistryV2Rule[]>, path: string, { value, line, platform, stack }: RuntimeDeclaration): DetectorFinding | undefined
/// ```
pub fn finding_for(
    _by_purl_1: &serde_json::Value,
    _path_2: &str,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "findingFor")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/serverless.json")).rules)
/// ```
pub fn serverless_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_190_67()
/// ```
pub fn serverless_detector_new_callback_190_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn serverless_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn serverless_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_230_7(left, right)
/// ```
pub fn serverless_detector_analyze_callback_230_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_230_7")
}

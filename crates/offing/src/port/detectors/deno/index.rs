//! Scaffold for `src/detectors/deno/index.ts`.

const SOURCE: &str = "src/detectors/deno/index.ts";

/// ```typescript
/// callback_68_9([kind, purl])
/// ```
pub fn callback_68_9(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_9")
}

/// ```typescript
/// callback_70_5({ value, line }: { value: string; line: number }): DenoDeclaration[]
/// ```
pub fn callback_68_9_callback_70_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_70_5")
}

/// ```typescript
/// denoBunFiles(root: string): Promise<string[]>
/// ```
pub fn deno_bun_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "denoBunFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn deno_bun_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_87_38(left, right)
/// ```
pub fn deno_bun_files_walk_callback_87_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_38")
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
/// declarationsFor(name: string, contents: string): DenoDeclaration[]
/// ```
pub fn declarations_for(
    _name_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declarationsFor")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/deno.json")).rules)
/// ```
pub fn deno_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_143_67()
/// ```
pub fn deno_detector_new_callback_143_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn deno_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn deno_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// report(rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn deno_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "report")
}

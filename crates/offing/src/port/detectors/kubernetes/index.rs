//! Scaffold for `src/detectors/kubernetes/index.ts`.

const SOURCE: &str = "src/detectors/kubernetes/index.ts";

/// ```typescript
/// looksLikeHelmTemplateOutput(contents: string): boolean
/// ```
pub fn looks_like_helm_template_output(_contents_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "looksLikeHelmTemplateOutput")
}

/// ```typescript
/// helmRepositoryPurl(repository: string): string | undefined
/// ```
pub fn helm_repository_purl(_repository_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "helmRepositoryPurl")
}

/// ```typescript
/// fileCandidate(directory: string, entry: Dirent, isChart: boolean): Candidate | undefined
/// ```
pub fn file_candidate(
    _directory_1: &str,
    _entry_2: &serde_json::Value,
    _is_chart_3: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileCandidate")
}

/// ```typescript
/// directoryAction(directory: string, entry: Dirent, isChart: boolean): DirectoryAction
/// ```
pub fn directory_action(
    _directory_1: &str,
    _entry_2: &serde_json::Value,
    _is_chart_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "directoryAction")
}

/// ```typescript
/// candidateFiles(root: string): Promise<Candidate[]>
/// ```
pub fn candidate_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidateFiles")
}

/// ```typescript
/// entriesOf(directory: string)
/// ```
pub fn candidate_files_entries_of(_directory_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "entriesOf")
}

/// ```typescript
/// callback_125_27(left, right)
/// ```
pub fn candidate_files_entries_of_callback_125_27(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_27")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn candidate_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_134_34(entry)
/// ```
pub fn candidate_files_walk_callback_134_34(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_34")
}

/// ```typescript
/// templates(directory: string, depth: number): Promise<void>
/// ```
pub fn candidate_files_templates(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "templates")
}

/// ```typescript
/// releases(path: string, contents: string): ReleaseParseResult | undefined
/// ```
pub fn releases(_path_1: &str, _contents_2: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "releases")
}

/// ```typescript
/// apiDeclarations(kind: FileKind, contents: string): ApiDeclaration[]
/// ```
pub fn api_declarations(
    _kind_1: &serde_json::Value,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "apiDeclarations")
}

/// ```typescript
/// callback_192_48(entry): entry is ApiDeclaration
/// ```
pub fn api_declarations_callback_192_48(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_192_48")
}

/// ```typescript
/// declarations(root: string): Promise<{
///   apis: Located[];
///   dependencies: LocatedDependency[];
///   unclassified: DetectorUnclassifiedReference[];
/// }>
/// ```
pub fn declarations(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declarations")
}

/// ```typescript
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// report(findings: DetectorFinding[], rule: RegistryV2Rule, path: string, line: number, summary: string): void
/// ```
pub fn report(
    _findings_1: &[crate::types::DetectorFinding],
    _rule_2: &serde_json::Value,
    _path_3: &str,
    _line_4: f64,
    _summary_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// apiFindings(apis: readonly Located[], rules: ReadonlyMap<string, RegistryV2Rule[]>): DetectorFinding[]
/// ```
pub fn api_findings(
    _apis_1: &[serde_json::Value],
    _rules_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "apiFindings")
}

/// ```typescript
/// callback_278_34(item)
/// ```
pub fn api_findings_callback_278_34(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_34")
}

/// ```typescript
/// dependencyRule({ name, version, repository }: ChartDependencyDeclaration, rules: ReadonlyMap<string, RegistryV2Rule[]>, publishers: ReadonlyMap<string, string>): RegistryV2Rule | undefined
/// ```
pub fn dependency_rule(
    _binding_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
    _publishers_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "dependencyRule")
}

/// ```typescript
/// callback_301_70(item)
/// ```
pub fn dependency_rule_callback_301_70(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_70")
}

/// ```typescript
/// dependencyFindings(dependencies: readonly LocatedDependency[], rules: ReadonlyMap<string, RegistryV2Rule[]>, publishers: ReadonlyMap<string, string>): DetectorFinding[]
/// ```
pub fn dependency_findings(
    _dependencies_1: &[serde_json::Value],
    _rules_2: &serde_json::Value,
    _publishers_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "dependencyFindings")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn kubernetes_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn kubernetes_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

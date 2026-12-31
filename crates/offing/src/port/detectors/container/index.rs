//! Scaffold for `src/detectors/container/index.ts`.

const SOURCE: &str = "src/detectors/container/index.ts";

/// ```typescript
/// candidates({ path, declarations }: LineageDocument): Candidate[]
/// ```
pub fn candidates(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidates")
}

/// ```typescript
/// callback_83_27(declaration): Candidate
/// ```
pub fn candidates_callback_83_27(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_27")
}

/// ```typescript
/// manifestCandidates(root: string): Promise<Candidate[]>
/// ```
pub fn manifest_candidates(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifestCandidates")
}

/// ```typescript
/// callback_101_57()
/// ```
pub fn manifest_candidates_callback_101_57() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_57")
}

/// ```typescript
/// versionBounds(runtime: Runtime, value: string): { lowest: string; highest: string } | undefined
/// ```
pub fn version_bounds(
    _runtime_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "versionBounds")
}

/// ```typescript
/// matchingRuntimeRule(rules: readonly RegistryV2Rule[], runtime: Runtime, value: string): RegistryV2Rule | undefined
/// ```
pub fn matching_runtime_rule(
    _rules_1: &[serde_json::Value],
    _runtime_2: &serde_json::Value,
    _value_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matchingRuntimeRule")
}

/// ```typescript
/// callback_143_21(rule)
/// ```
pub fn matching_runtime_rule_callback_143_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_21")
}

/// ```typescript
/// osReleaseVersion(osRelease: RootfsOsRelease): string | undefined
/// ```
pub fn os_release_version(_os_release_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "osReleaseVersion")
}

/// ```typescript
/// osVersionBounds(value: string): { lowest: string; highest: string } | undefined
/// ```
pub fn os_version_bounds(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "osVersionBounds")
}

/// ```typescript
/// matchingOsRule(rules: ReadonlyMap<string, RegistryV2Rule[]>, osRelease: RootfsOsRelease): RegistryV2Rule | undefined
/// ```
pub fn matching_os_rule(
    _rules_1: &serde_json::Value,
    _os_release_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matchingOsRule")
}

/// ```typescript
/// callback_177_53(rule)
/// ```
pub fn matching_os_rule_callback_177_53(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_177_53")
}

/// ```typescript
/// rootfsRuleFinding(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding
/// ```
pub fn rootfs_rule_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "rootfsRuleFinding")
}

/// ```typescript
/// osFinding(snapshot: RootfsSnapshot, osRules: ReadonlyMap<string, RegistryV2Rule[]>): DetectorFinding | undefined
/// ```
pub fn os_finding(
    _snapshot_1: &serde_json::Value,
    _os_rules_2: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "osFinding")
}

/// ```typescript
/// rootfsFindings(snapshots: readonly RootfsSnapshot[], osRules: ReadonlyMap<string, RegistryV2Rule[]>, runtimeRules: ReadonlyMap<Runtime, RegistryV2Rule[]>): DetectorFinding[]
/// ```
pub fn rootfs_findings(
    _snapshots_1: &[serde_json::Value],
    _os_rules_2: &serde_json::Value,
    _runtime_rules_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "rootfsFindings")
}

/// ```typescript
/// loadRuntimeRules(found: readonly Candidate[], rootfs: readonly RootfsSnapshot[]): Promise<Map<Runtime, RegistryV2Rule[]>>
/// ```
pub fn load_runtime_rules(
    _found_1: &[serde_json::Value],
    _rootfs_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadRuntimeRules")
}

/// ```typescript
/// callback_257_15(candidate): candidate is RuntimeCandidate
/// ```
pub fn load_runtime_rules_callback_257_15(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_257_15")
}

/// ```typescript
/// callback_258_12(candidate)
/// ```
pub fn load_runtime_rules_callback_258_12(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_12")
}

/// ```typescript
/// callback_259_23(snapshot)
/// ```
pub fn load_runtime_rules_callback_259_23(
    _snapshot_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_259_23")
}

/// ```typescript
/// callback_259_59(evidence)
/// ```
pub fn load_runtime_rules_callback_259_23_callback_259_59(
    _evidence_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_259_59")
}

/// ```typescript
/// callback_267_9(rule)
/// ```
pub fn load_runtime_rules_callback_267_9(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_9")
}

/// ```typescript
/// candidateFinding(rule: RegistryV2Rule, location: Location, summary: string, withDeadline: boolean): DetectorFinding
/// ```
pub fn candidate_finding(
    _rule_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _summary_3: &str,
    _with_deadline_4: bool,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "candidateFinding")
}

/// ```typescript
/// analyzeRuntimeCandidate(candidate: RuntimeCandidate, location: Location, context: CandidateContext): CandidateResult
/// ```
pub fn analyze_runtime_candidate(
    _candidate_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeRuntimeCandidate")
}

/// ```typescript
/// analyzeMarkerCandidate(candidate: MaintainerCandidate | LegacyEnvCandidate, location: Location, context: CandidateContext): CandidateResult
/// ```
pub fn analyze_marker_candidate(
    _candidate_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeMarkerCandidate")
}

/// ```typescript
/// analyzeDynamicImage(candidate: ImageCandidate, location: Location, context: CandidateContext): CandidateResult
/// ```
pub fn analyze_dynamic_image(
    _candidate_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeDynamicImage")
}

/// ```typescript
/// analyzeImage(candidate: ImageCandidate, location: Location, context: CandidateContext): CandidateResult
/// ```
pub fn analyze_image(
    _candidate_1: &serde_json::Value,
    _location_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeImage")
}

/// ```typescript
/// analyzeCandidate(candidate: Candidate, context: CandidateContext): CandidateResult
/// ```
pub fn analyze_candidate(
    _candidate_1: &serde_json::Value,
    _context_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeCandidate")
}

/// ```typescript
/// hasLinkEvidence(inputs: LineageInputs): boolean
/// ```
pub fn has_link_evidence(_inputs_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasLinkEvidence")
}

/// ```typescript
/// callback_375_27({ stages })
/// ```
pub fn has_link_evidence_callback_375_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_375_27")
}

/// ```typescript
/// callback_377_9({ copies, parent, reference, resolved })
/// ```
pub fn has_link_evidence_callback_375_27_callback_377_9(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_377_9")
}

/// ```typescript
/// addLineageFindings(findings: DetectorFinding[], inputs: LineageInputs, imageRules: ImageRules): Promise<DetectorFinding[]>
/// ```
pub fn add_lineage_findings(
    _findings_1: &[crate::types::DetectorFinding],
    _inputs_2: &serde_json::Value,
    _image_rules_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "addLineageFindings")
}

/// ```typescript
/// callback_395_39(finding)
/// ```
pub fn add_lineage_findings_callback_395_39(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_395_39")
}

/// ```typescript
/// callback_396_76(rule)
/// ```
pub fn add_lineage_findings_callback_396_76(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_396_76")
}

/// ```typescript
/// osPackages(root: string, documents: LineageInputs["documents"], rootfs: readonly RootfsSnapshot[]): Promise<PackageResults>
/// ```
pub fn os_packages(
    _root_1: &str,
    _documents_2: &serde_json::Value,
    _rootfs_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "osPackages")
}

/// ```typescript
/// callback_427_52({ packages, osRelease })
/// ```
pub fn os_packages_callback_427_52(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_427_52")
}

/// ```typescript
/// callback_432_69()
/// ```
pub fn os_packages_callback_432_69() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_432_69")
}

/// ```typescript
/// callback_436_31({ findings })
/// ```
pub fn os_packages_callback_436_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_436_31")
}

/// ```typescript
/// callback_437_35({ unclassified })
/// ```
pub fn os_packages_callback_437_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_437_35")
}

/// ```typescript
/// containerRules(): Promise<readonly RegistryV2Rule[]>
/// ```
pub fn container_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "containerRules")
}

/// ```typescript
/// offerExtendedSupport(findings: readonly DetectorFinding[], rules: readonly RegistryV2Rule[]): void
/// ```
pub fn offer_extended_support(
    _findings_1: &[crate::types::DetectorFinding],
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "offerExtendedSupport")
}

/// ```typescript
/// callback_454_29({ id })
/// ```
pub fn offer_extended_support_callback_454_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_454_29")
}

/// ```typescript
/// callback_461_7(candidate)
/// ```
pub fn offer_extended_support_callback_461_7(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_461_7")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn container_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn container_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_525_43(rule)
/// ```
pub fn container_detector_analyze_callback_525_43(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_525_43")
}

/// ```typescript
/// callback_526_42(rule)
/// ```
pub fn container_detector_analyze_callback_526_42(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_526_42")
}

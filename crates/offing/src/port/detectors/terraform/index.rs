//! Scaffold for `src/detectors/terraform/index.ts`.

const SOURCE: &str = "src/detectors/terraform/index.ts";

/// ```typescript
/// callback_87_5({ value, line }: { value: string; line: number })
/// ```
pub fn callback_87_5(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_5")
}

/// ```typescript
/// isPlanJsonFileName(name: string): boolean
/// ```
pub fn is_plan_json_file_name(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPlanJsonFileName")
}

/// ```typescript
/// terraformFiles(root: string): Promise<TerraformScanFiles>
/// ```
pub fn terraform_files(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "terraformFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn terraform_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_141_38(left, right)
/// ```
pub fn terraform_files_walk_callback_141_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_38")
}

/// ```typescript
/// providerPurl(namespace: string, name: string): string
/// ```
pub fn provider_purl(_namespace_1: &str, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "providerPurl")
}

/// ```typescript
/// providerSource(source: string | undefined, localName: string): { namespace: string; name: string } | undefined
/// ```
pub fn provider_source(
    _source_1: Option<&str>,
    _local_name_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "providerSource")
}

/// ```typescript
/// callback_175_44(part)
/// ```
pub fn provider_source_callback_175_44(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_44")
}

/// ```typescript
/// rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_purl(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByPurl")
}

/// ```typescript
/// containsAll(rule: RegistryV2Rule, versions: readonly string[]): boolean
/// ```
pub fn contains_all(
    _rule_1: &serde_json::Value,
    _versions_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "containsAll")
}

/// ```typescript
/// callback_199_27(version)
/// ```
pub fn contains_all_callback_199_27(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_27")
}

/// ```typescript
/// firstMatchingRule(rules: readonly RegistryV2Rule[], ...versions: string[]): RegistryV2Rule | undefined
/// ```
pub fn first_matching_rule(
    _rules_1: &[serde_json::Value],
    _versions_2: &[String],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstMatchingRule")
}

/// ```typescript
/// callback_207_21(rule)
/// ```
pub fn first_matching_rule_callback_207_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_21")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// ruleForDeclared(rules: readonly RegistryV2Rule[], value: string): RegistryV2Rule | undefined
/// ```
pub fn rule_for_declared(
    _rules_1: &[serde_json::Value],
    _value_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForDeclared")
}

/// ```typescript
/// ruleForPartialVersion(rules: readonly RegistryV2Rule[], value: string): RegistryV2Rule | undefined
/// ```
pub fn rule_for_partial_version(
    _rules_1: &[serde_json::Value],
    _value_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForPartialVersion")
}

/// ```typescript
/// callback_241_21(rule)
/// ```
pub fn rule_for_partial_version_callback_241_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_241_21")
}

/// ```typescript
/// createScan(rules: readonly RegistryV2Rule[]): TerraformScan
/// ```
pub fn create_scan(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createScan")
}

/// ```typescript
/// isLegacyRule(rule: RegistryV2Rule): boolean
/// ```
pub fn create_scan_is_legacy_rule(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLegacyRule")
}

/// ```typescript
/// callback_261_57(rule)
/// ```
pub fn create_scan_callback_261_57(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_261_57")
}

/// ```typescript
/// callback_263_57(rule)
/// ```
pub fn create_scan_callback_263_57(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_263_57")
}

/// ```typescript
/// ruleDetails(rule: RegistryV2Rule): Pick<DetectorFinding, "replacement" | "deadline" | "migration" | "sources">
/// ```
pub fn rule_details(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ruleDetails")
}

/// ```typescript
/// ruleFinding(rule: RegistryV2Rule, path: string, locationKey: number | string, summary: string, evidenceLine?: number): DetectorFinding
/// ```
pub fn rule_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _location_key_3: &serde_json::Value,
    _summary_4: &str,
    _evidence_line_5: Option<f64>,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "ruleFinding")
}

/// ```typescript
/// legacyFinding(rule: RegistryV2Rule, path: string, declaration: TerraformLegacyDeclaration, summary: string): DetectorFinding
/// ```
pub fn legacy_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
    _summary_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "legacyFinding")
}

/// ```typescript
/// providerRules(scan: TerraformScan, namespace: string, name: string): readonly RegistryV2Rule[]
/// ```
pub fn provider_rules(
    _scan_1: &serde_json::Value,
    _namespace_2: &str,
    _name_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "providerRules")
}

/// ```typescript
/// readText(file: string): Promise<string | undefined>
/// ```
pub fn read_text(_file_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// scanVersionFile(scan: TerraformScan, path: string, name: string, contents: string): void
/// ```
pub fn scan_version_file(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _name_3: &str,
    _contents_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanVersionFile")
}

/// ```typescript
/// scanLockFile(scan: TerraformScan, path: string, contents: string): void
/// ```
pub fn scan_lock_file(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanLockFile")
}

/// ```typescript
/// scanDeclaration(scan: TerraformScan, path: string, declaration: TerraformDeclaration): void
/// ```
pub fn scan_declaration(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanDeclaration")
}

/// ```typescript
/// scanLegacyForm(scan: TerraformScan, path: string, declaration: TerraformLegacyDeclaration): void
/// ```
pub fn scan_legacy_form(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanLegacyForm")
}

/// ```typescript
/// unjudgedReason(value: string): string
/// ```
pub fn unjudged_reason(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unjudgedReason")
}

/// ```typescript
/// scanManagedKubernetes(scan: TerraformScan, path: string, declaration: ManagedKubernetesDeclaration): void
/// ```
pub fn scan_managed_kubernetes(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanManagedKubernetes")
}

/// ```typescript
/// scanConfigurationFile(scan: TerraformScan, path: string, contents: string): void
/// ```
pub fn scan_configuration_file(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanConfigurationFile")
}

/// ```typescript
/// planDeclarationRule(scan: TerraformScan, declaration: TerraformPlanDeclaration): RegistryV2Rule | undefined
/// ```
pub fn plan_declaration_rule(
    _scan_1: &serde_json::Value,
    _declaration_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planDeclarationRule")
}

/// ```typescript
/// planDeclarationSummary(path: string, declaration: TerraformPlanDeclaration, rule: RegistryV2Rule): string
/// ```
pub fn plan_declaration_summary(
    _path_1: &str,
    _declaration_2: &serde_json::Value,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "planDeclarationSummary")
}

/// ```typescript
/// scanPlanDeclaration(scan: TerraformScan, path: string, declaration: TerraformPlanDeclaration, line: number): void
/// ```
pub fn scan_plan_declaration(
    _scan_1: &serde_json::Value,
    _path_2: &str,
    _declaration_3: &serde_json::Value,
    _line_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanPlanDeclaration")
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
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () => [
///       ...validateRegistryV2(await loadDataFile("registry/terraform.json")).rules,
///       ...validateRegistryV2(await loadDataFile("registry/database.json")).rules,
///       ...validateRegistryV2(await loadDataFile("registry/kubernetes.json")).rules.filter((rule) =>
///         Object.values(MANAGED_KUBERNETES_PURLS).includes(rule.purl),
///       ),
///     ])
/// ```
pub fn terraform_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_552_67()
/// ```
pub fn terraform_detector_new_callback_552_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_552_67")
}

/// ```typescript
/// callback_555_90(rule)
/// ```
pub fn terraform_detector_new_callback_552_67_callback_555_90(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_555_90")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn terraform_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn terraform_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

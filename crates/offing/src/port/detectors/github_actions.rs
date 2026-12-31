//! Scaffold for `src/detectors/github-actions.ts`.

const SOURCE: &str = "src/detectors/github-actions.ts";

/// ```typescript
/// actionRuleIndex(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn action_rule_index(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionRuleIndex")
}

/// ```typescript
/// loadRegistry()
/// ```
pub fn load_registry() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadRegistry")
}

/// ```typescript
/// loadShaRegistry(read: (path: string) => Promise<unknown> = loadDataFile): Promise<Map<string, ReadonlyMap<string, string>>>
/// ```
pub fn load_sha_registry(
    _read_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadShaRegistry")
}

/// ```typescript
/// findWorkflowFiles(root: string): Promise<string[]>
/// ```
pub fn find_workflow_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findWorkflowFiles")
}

/// ```typescript
/// callback_111_15(entry)
/// ```
pub fn find_workflow_files_callback_111_15(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_15")
}

/// ```typescript
/// callback_112_12(entry)
/// ```
pub fn find_workflow_files_callback_112_12(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_12")
}

/// ```typescript
/// parseActionReferences(contents: string): ActionReference[]
/// ```
pub fn parse_action_references(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseActionReferences")
}

/// ```typescript
/// matchingActionRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined
/// ```
pub fn matching_action_rule(
    _rules_1: &[serde_json::Value],
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matchingActionRule")
}

/// ```typescript
/// callback_153_18(part)
/// ```
pub fn matching_action_rule_callback_153_18(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_18")
}

/// ```typescript
/// callback_157_21(rule)
/// ```
pub fn matching_action_rule_callback_157_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_21")
}

/// ```typescript
/// judgeSetupRuntime({ component, input, runtime, classify, versions }: SetupRuntimeInput, contents: string, path: string, rules: readonly RegistryV2Rule[], findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): void
/// ```
pub fn judge_setup_runtime(
    _binding_1: &serde_json::Value,
    _contents_2: &str,
    _path_3: &str,
    _rules_4: &[serde_json::Value],
    _findings_5: &[crate::types::DetectorFinding],
    _unclassified_6: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeSetupRuntime")
}

/// ```typescript
/// skip(reason: string)
/// ```
pub fn judge_setup_runtime_skip(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "skip")
}

/// ```typescript
/// covers(rule: RegistryV2Rule, value: string)
/// ```
pub fn judge_setup_runtime_covers(
    _rule_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "covers")
}

/// ```typescript
/// callback_216_29(item)
/// ```
pub fn judge_setup_runtime_callback_216_29(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_216_29")
}

/// ```typescript
/// callback_220_27(item)
/// ```
pub fn judge_setup_runtime_callback_220_27(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_27")
}

/// ```typescript
/// loadRuntimeRules(file: string, purl: string, idPrefix: string): Promise<RegistryV2Rule[]>
/// ```
pub fn load_runtime_rules(
    _file_1: &str,
    _purl_2: &str,
    _id_prefix_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "loadRuntimeRules")
}

/// ```typescript
/// callback_228_5(rule)
/// ```
pub fn load_runtime_rules_callback_228_5(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_5")
}

/// ```typescript
/// unresolvedShaReference(reference: ActionReference, path: string): DetectorUnclassifiedReference | undefined
/// ```
pub fn unresolved_sha_reference(
    _reference_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<Option<crate::types::DetectorUnclassifiedReference>> {
    crate::stub(SOURCE, "unresolvedShaReference")
}

/// ```typescript
/// judgeReference(rules: readonly RegistryV2Rule[], reference: ActionReference, shas: ReadonlyMap<string, string> | undefined): { rule: RegistryV2Rule; resolved: ResolvedReference } | undefined
/// ```
pub fn judge_reference(
    _rules_1: &[serde_json::Value],
    _reference_2: &serde_json::Value,
    _shas_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "judgeReference")
}

/// ```typescript
/// callback_264_18({ vers })
/// ```
pub fn judge_reference_callback_264_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_18")
}

/// ```typescript
/// replacementOf(rule: DeprecationRule & Pick<RegistryV2Rule, "replacements">): string | undefined
/// ```
pub fn replacement_of(_rule_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "replacementOf")
}

/// ```typescript
/// callback_270_48({ kind })
/// ```
pub fn replacement_of_callback_270_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_270_48")
}

/// ```typescript
/// callback_270_88({ name })
/// ```
pub fn replacement_of_callback_270_88(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_270_88")
}

/// ```typescript
/// outdatedActionFinding(reference: ActionReference, rule: DeprecationRule & Pick<RegistryV2Rule, "replacements">, resolved: ResolvedReference, path: string): DetectorFinding
/// ```
pub fn outdated_action_finding(
    _reference_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _resolved_3: &serde_json::Value,
    _path_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "outdatedActionFinding")
}

/// ```typescript
/// judgeActionReferences(contents: string, path: string, rulesByAction: ReadonlyMap<string, RegistryV2Rule[]>, shaRegistry: ReadonlyMap<string, ReadonlyMap<string, string>>, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): void
/// ```
pub fn judge_action_references(
    _contents_1: &str,
    _path_2: &str,
    _rules_by_action_3: &serde_json::Value,
    _sha_registry_4: &serde_json::Value,
    _findings_5: &[crate::types::DetectorFinding],
    _unclassified_6: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeActionReferences")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn git_hub_actions_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_339_22({ id })
/// ```
pub fn git_hub_actions_detector_analyze_callback_339_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_339_22")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<readonly DetectorFinding[]>
/// ```
pub fn git_hub_actions_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

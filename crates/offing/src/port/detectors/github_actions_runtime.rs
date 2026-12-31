//! Scaffold for `src/detectors/github-actions-runtime.ts`.

const SOURCE: &str = "src/detectors/github-actions-runtime.ts";

/// ```typescript
/// noticeSource(rule: RegistryV2Rule | undefined)
/// ```
pub fn notice_source(_rule_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "noticeSource")
}

/// ```typescript
/// callback_15_29(source)
/// ```
pub fn notice_source_callback_15_29(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_29")
}

/// ```typescript
/// actionRuntime(contents: string): { node: Scalar<string>; line: number } | undefined
/// ```
pub fn action_runtime(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "actionRuntime")
}

/// ```typescript
/// isRuntimeNode(node: unknown): node is Scalar<string>
/// ```
pub fn is_runtime_node(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRuntimeNode")
}

/// ```typescript
/// actionRuntimeFinding(contents: string, path: string, nodeLegacy: RegistryV2Rule | undefined, actionRules: readonly RegistryV2Rule[] = []): DetectorFinding | undefined
/// ```
pub fn action_runtime_finding(
    _contents_1: &str,
    _path_2: &str,
    _node_legacy_3: Option<&serde_json::Value>,
    _action_rules_4: Option<&[serde_json::Value]>,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "actionRuntimeFinding")
}

/// ```typescript
/// callback_48_40(rule)
/// ```
pub fn action_runtime_finding_callback_48_40(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_40")
}

/// ```typescript
/// callback_49_39(rule)
/// ```
pub fn action_runtime_finding_callback_49_39(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_39")
}

/// ```typescript
/// callback_51_5(source, index, all): source is NonNullable<typeof source>
/// ```
pub fn action_runtime_finding_callback_51_5(
    _source_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _all_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_51_5")
}

/// ```typescript
/// callback_52_45(item)
/// ```
pub fn action_runtime_finding_callback_51_5_callback_52_45(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_45")
}

/// ```typescript
/// installedPythonRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined
/// ```
pub fn installed_python_rule(
    _rules_1: &[serde_json::Value],
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "installedPythonRule")
}

/// ```typescript
/// callback_79_21(rule)
/// ```
pub fn installed_python_rule_callback_79_21(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_21")
}

/// ```typescript
/// judgeSetupPython(contents: string, path: string, rules: readonly RegistryV2Rule[], findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): void
/// ```
pub fn judge_setup_python(
    _contents_1: &str,
    _path_2: &str,
    _rules_3: &[serde_json::Value],
    _findings_4: &[crate::types::DetectorFinding],
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeSetupPython")
}

//! Scaffold for `src/detectors/github-actions-setup.ts`.

const SOURCE: &str = "src/detectors/github-actions-setup.ts";

/// ```typescript
/// setupAction(component: string, key: string, rest: Omit<SetupAction, "action" | "component" | "key">)
/// ```
pub fn setup_action(
    _component_1: &str,
    _key_2: &str,
    _rest_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setupAction")
}

/// ```typescript
/// javaPlain(value: string): string
/// ```
pub fn java_plain(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "javaPlain")
}

/// ```typescript
/// plain(value)
/// ```
pub fn plain(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plain")
}

/// ```typescript
/// plain(value)
/// ```
pub fn plain_2(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plain")
}

/// ```typescript
/// versions(contents: string, setup: SetupAction): SetupNodeVersion[]
/// ```
pub fn versions(
    _contents_1: &str,
    _setup_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "versions")
}

/// ```typescript
/// callback_87_56(entry)
/// ```
pub fn versions_callback_87_56(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_56")
}

/// ```typescript
/// callback_89_41(value, index)
/// ```
pub fn versions_callback_87_56_callback_89_41(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_41")
}

/// ```typescript
/// judgeRuntimeVersion(setup: RuntimeSource, entry: SetupNodeVersion, path: string, rules: readonly RegistryV2Rule[]): { finding?: DetectorFinding; reason?: string }
/// ```
pub fn judge_runtime_version(
    _setup_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
    _path_3: &str,
    _rules_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeRuntimeVersion")
}

/// ```typescript
/// covers(rule: RegistryV2Rule, value: string)
/// ```
pub fn judge_runtime_version_covers(
    _rule_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "covers")
}

/// ```typescript
/// callback_123_27(item)
/// ```
pub fn judge_runtime_version_callback_123_27(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_27")
}

/// ```typescript
/// callback_128_21(item)
/// ```
pub fn judge_runtime_version_callback_128_21(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_21")
}

/// ```typescript
/// judgeSetupActions(contents: string, path: string, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): Promise<void>
/// ```
pub fn judge_setup_actions(
    _contents_1: &str,
    _path_2: &str,
    _findings_3: &[crate::types::DetectorFinding],
    _unclassified_4: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeSetupActions")
}

/// ```typescript
/// callback_145_54(entry)
/// ```
pub fn judge_setup_actions_callback_145_54(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_54")
}

/// ```typescript
/// callback_148_7(rule)
/// ```
pub fn judge_setup_actions_callback_148_7(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_7")
}

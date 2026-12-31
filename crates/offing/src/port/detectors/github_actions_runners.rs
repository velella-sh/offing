//! Scaffold for `src/detectors/github-actions-runners.ts`.

const SOURCE: &str = "src/detectors/github-actions-runners.ts";

/// ```typescript
/// labelNodes(value: unknown, document: Document): unknown[]
/// ```
pub fn label_nodes(
    _value_1: &serde_json::Value,
    _document_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "labelNodes")
}

/// ```typescript
/// callback_23_42(item)
/// ```
pub fn label_nodes_callback_23_42(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_42")
}

/// ```typescript
/// runnerLabels(contents: string, declared: ReadonlySet<string> = NONE): RunnerLabel[]
/// ```
pub fn runner_labels(
    _contents_1: &str,
    _declared_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runnerLabels")
}

/// ```typescript
/// own({ value }: { value: string })
/// ```
pub fn runner_labels_own(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "own")
}

/// ```typescript
/// callback_43_29({ value: job })
/// ```
pub fn runner_labels_callback_43_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_29")
}

/// ```typescript
/// callback_51_71(node)
/// ```
pub fn runner_labels_callback_43_29_callback_51_71(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_71")
}

/// ```typescript
/// callback_55_21(values)
/// ```
pub fn runner_labels_callback_43_29_callback_55_21(
    _values_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_21")
}

/// ```typescript
/// callback_56_33(label)
/// ```
pub fn runner_labels_callback_43_29_callback_56_33(
    _label_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_33")
}

/// ```typescript
/// runnerRuleIndex(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule>
/// ```
pub fn runner_rule_index(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runnerRuleIndex")
}

/// ```typescript
/// judgeRunners(contents: string, path: string, rules: ReadonlyMap<string, RegistryV2Rule>, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): void
/// ```
pub fn judge_runners(
    _contents_1: &str,
    _path_2: &str,
    _rules_3: &serde_json::Value,
    _findings_4: &[crate::types::DetectorFinding],
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeRunners")
}

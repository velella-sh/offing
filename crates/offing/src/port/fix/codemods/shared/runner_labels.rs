//! Scaffold for `src/fix/codemods/shared/runner-labels.ts`.

const SOURCE: &str = "src/fix/codemods/shared/runner-labels.ts";

/// ```typescript
/// literal(node: unknown): node is Literal
/// ```
pub fn literal(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// matrixSource(job: YAMLMap, key: string): Source | undefined
/// ```
pub fn matrix_source(
    _job_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "matrixSource")
}

/// ```typescript
/// callback_48_48(name)
/// ```
pub fn matrix_source_callback_48_48(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_48")
}

/// ```typescript
/// callback_51_31(entry)
/// ```
pub fn matrix_source_callback_48_48_callback_51_31(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_31")
}

/// ```typescript
/// sourcesOf(document: Document): Source[]
/// ```
pub fn sources_of(_document_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sourcesOf")
}

/// ```typescript
/// callback_63_29({ value: job })
/// ```
pub fn sources_of_callback_63_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_29")
}

/// ```typescript
/// callback_66_20({ value })
/// ```
pub fn sources_of_callback_63_29_callback_66_20(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_20")
}

/// ```typescript
/// callback_67_32({ value })
/// ```
pub fn sources_of_callback_63_29_callback_67_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_32")
}

/// ```typescript
/// callback_68_79(key)
/// ```
pub fn sources_of_callback_63_29_callback_68_79(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_79")
}

/// ```typescript
/// duplicates(contents: string, job: number): number
/// ```
pub fn duplicates(_contents_1: &str, _job_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "duplicates")
}

/// ```typescript
/// callback_78_33(combination)
/// ```
pub fn duplicates_callback_78_33(
    _combination_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_33")
}

/// ```typescript
/// callback_81_14([key, value])
/// ```
pub fn duplicates_callback_78_33_callback_81_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_14")
}

/// ```typescript
/// callback_82_15([a], [b])
/// ```
pub fn duplicates_callback_78_33_callback_82_15(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_15")
}

/// ```typescript
/// namedElsewhere(job: YAMLMap, label: string, edited: ReadonlySet<unknown>): boolean
/// ```
pub fn named_elsewhere(
    _job_1: &serde_json::Value,
    _label_2: &str,
    _edited_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "namedElsewhere")
}

/// ```typescript
/// Scalar(_, node)
/// ```
pub fn named_elsewhere_scalar(
    _unnamed_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Scalar")
}

/// ```typescript
/// rewrite(contents: string, node: Literal, next: string): Edit | undefined
/// ```
pub fn rewrite(
    _contents_1: &str,
    _node_2: &serde_json::Value,
    _next_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// removal(contents: string, list: YAMLSeq, node: Literal): Edit | undefined
/// ```
pub fn removal(
    _contents_1: &str,
    _list_2: &serde_json::Value,
    _node_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "removal")
}

/// ```typescript
/// editsFor(contents: string, source: Source, label: string, next: string): Edit[] | string
/// ```
pub fn edits_for(
    _contents_1: &str,
    _source_2: &serde_json::Value,
    _label_3: &str,
    _next_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// same(value: string, other: string)
/// ```
pub fn edits_for_same(_value_1: &str, _other_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "same")
}

/// ```typescript
/// callback_130_36(node)
/// ```
pub fn edits_for_callback_130_36(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_36")
}

/// ```typescript
/// callback_131_37(node)
/// ```
pub fn edits_for_callback_131_37(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_37")
}

/// ```typescript
/// callback_133_18(node)
/// ```
pub fn edits_for_callback_133_18(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_18")
}

/// ```typescript
/// callback_136_38(node)
/// ```
pub fn edits_for_callback_136_38(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_38")
}

/// ```typescript
/// callback_138_52(node)
/// ```
pub fn edits_for_callback_138_52(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_52")
}

/// ```typescript
/// callback_141_27(node)
/// ```
pub fn edits_for_callback_141_27(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_27")
}

/// ```typescript
/// callback_144_22(edit)
/// ```
pub fn edits_for_callback_144_22(
    _edit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_22")
}

/// ```typescript
/// rulesByLabel(): Promise<Map<string, RegistryV2Rule>>
/// ```
pub fn rules_by_label() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByLabel")
}

/// ```typescript
/// planFinding(workflow: Workflow, finding: Finding, planned: Map<YAMLMap, JobPlan>): string | undefined
/// ```
pub fn plan_finding(
    _workflow_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _planned_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "planFinding")
}

/// ```typescript
/// callback_172_7(item)
/// ```
pub fn plan_finding_callback_172_7(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_7")
}

/// ```typescript
/// distinctEdits(contents: string, document: Document, planned: ReadonlyMap<YAMLMap, JobPlan>, decline: (finding: Finding, reason: string) => void): Edit[]
/// ```
pub fn distinct_edits(
    _contents_1: &str,
    _document_2: &serde_json::Value,
    _planned_3: &serde_json::Value,
    _decline_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "distinctEdits")
}

/// ```typescript
/// callback_200_54(pair)
/// ```
pub fn distinct_edits_callback_200_54(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_54")
}

/// ```typescript
/// planRunnerLabels(contents: string, findings: readonly Finding[], refuse: Refuse | undefined): Promise<Edit[]>
/// ```
pub fn plan_runner_labels(
    _contents_1: &str,
    _findings_2: &[crate::types::Finding],
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "planRunnerLabels")
}

/// ```typescript
/// Alias()
/// ```
pub fn plan_runner_labels_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// callback_235_53(finding, reason)
/// ```
pub fn plan_runner_labels_callback_235_53(
    _finding_1: &serde_json::Value,
    _reason_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_53")
}

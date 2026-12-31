//! Scaffold for `src/fix/kubernetes.ts`.

const SOURCE: &str = "src/fix/kubernetes.ts";

/// ```typescript
/// rewriteTarget(finding: Finding): ApiEdit | undefined
/// ```
pub fn rewrite_target(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rewriteTarget")
}

/// ```typescript
/// isChartFinding(finding: Finding): boolean
/// ```
pub fn is_chart_finding(_finding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isChartFinding")
}

/// ```typescript
/// collectTargets(result: ScanResult, refuse: Refuse | undefined): Map<string, Targets>
/// ```
pub fn collect_targets(
    _result_1: &crate::types::ScanResult,
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectTargets")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_116_65([a], [b])
/// ```
pub fn plan_callback_116_65(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_65")
}

/// ```typescript
/// decline(reason: string)
/// ```
pub fn plan_decline(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_126_61()
/// ```
pub fn plan_callback_126_61() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_61")
}

/// ```typescript
/// callback_139_34({ structural })
/// ```
pub fn plan_callback_139_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_34")
}

/// ```typescript
/// apiEdits(before: string, path: string, targets: ReadonlyMap<number, ApiEdit>, findings: readonly Finding[], refuse: Refuse | undefined): Edit[]
/// ```
pub fn api_edits(
    _before_1: &str,
    _path_2: &str,
    _targets_3: &serde_json::Value,
    _findings_4: &[crate::types::Finding],
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "apiEdits")
}

/// ```typescript
/// callback_157_41({ structural })
/// ```
pub fn api_edits_callback_157_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_41")
}

/// ```typescript
/// callback_165_47({ location })
/// ```
pub fn api_edits_callback_165_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_47")
}

/// ```typescript
/// apiLineEdits(edit: ApiEdit, line: string, number: number, offset: number, helm: boolean, template: ReturnType<typeof parseTemplate>, manifest: ReturnType<typeof readManifest> | undefined, contents: string): Edit[] | string
/// ```
#[allow(clippy::too_many_arguments)]
pub fn api_line_edits(
    _edit_1: &serde_json::Value,
    _line_2: &str,
    _number_3: f64,
    _offset_4: f64,
    _helm_5: bool,
    _template_6: &serde_json::Value,
    _manifest_7: Option<&serde_json::Value>,
    _contents_8: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "apiLineEdits")
}

/// ```typescript
/// callback_187_54({ line, value })
/// ```
pub fn api_line_edits_callback_187_54(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_187_54")
}

/// ```typescript
/// helmStructuralReason(before: string, number: number, structural: NonNullable<ApiEdit["structural"]>, template: ReturnType<typeof parseTemplate>): string | undefined
/// ```
pub fn helm_structural_reason(
    _before_1: &str,
    _number_2: f64,
    _structural_3: &serde_json::Value,
    _template_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "helmStructuralReason")
}

/// ```typescript
/// callback_208_37(item)
/// ```
pub fn helm_structural_reason_callback_208_37(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_37")
}

/// ```typescript
/// helmSelectorNonEmpty(contents: string, apiLine: number, kindLine: number): boolean
/// ```
pub fn helm_selector_non_empty(
    _contents_1: &str,
    _api_line_2: f64,
    _kind_line_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "helmSelectorNonEmpty")
}

/// ```typescript
/// previousDocument(lines: readonly string[], before: number): number
/// ```
pub fn previous_document(_lines_1: &[String], _before_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "previousDocument")
}

/// ```typescript
/// nextDocument(lines: readonly string[], start: number): number
/// ```
pub fn next_document(_lines_1: &[String], _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "nextDocument")
}

/// ```typescript
/// findSpec(lines: readonly string[], start: number, end: number): number | undefined
/// ```
pub fn find_spec(
    _lines_1: &[String],
    _start_2: f64,
    _end_3: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "findSpec")
}

/// ```typescript
/// inlineSelectorNonEmpty(rest: string): boolean
/// ```
pub fn inline_selector_non_empty(_rest_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "inlineSelectorNonEmpty")
}

/// ```typescript
/// callback_266_53(item)
/// ```
pub fn inline_selector_non_empty_callback_266_53(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_266_53")
}

/// ```typescript
/// parseFlowValue(value: string): unknown
/// ```
pub fn parse_flow_value(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFlowValue")
}

/// ```typescript
/// selectorHasEntry(lines: readonly string[], selector: number, indent: number, end: number): boolean
/// ```
pub fn selector_has_entry(
    _lines_1: &[String],
    _selector_2: f64,
    _indent_3: f64,
    _end_4: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "selectorHasEntry")
}

/// ```typescript
/// selectorStep(line: string, trimmed: string, indent: number, field: SelectorField | undefined): SelectorStep
/// ```
pub fn selector_step(
    _line_1: &str,
    _trimmed_2: &str,
    _indent_3: f64,
    _field_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectorStep")
}

/// ```typescript
/// belongsToField(field: SelectorField, lineIndent: number, trimmed: string): boolean
/// ```
pub fn belongs_to_field(
    _field_1: &serde_json::Value,
    _line_indent_2: f64,
    _trimmed_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "belongsToField")
}

/// ```typescript
/// templateFieldOwner(line: string, trimmed: string, field: SelectorField | undefined): SelectorField | undefined
/// ```
pub fn template_field_owner(
    _line_1: &str,
    _trimmed_2: &str,
    _field_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "templateFieldOwner")
}

/// ```typescript
/// templateValueInside(value: string, fieldIndent: number): boolean
/// ```
pub fn template_value_inside(_value_1: &str, _field_indent_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "templateValueInside")
}

/// ```typescript
/// templateIndent(value: string): number | undefined
/// ```
pub fn template_indent(_value_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "templateIndent")
}

/// ```typescript
/// isTemplateDirective(trimmed: string): boolean
/// ```
pub fn is_template_directive(_trimmed_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTemplateDirective")
}

/// ```typescript
/// isSelectorControl(trimmed: string): boolean
/// ```
pub fn is_selector_control(_trimmed_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSelectorControl")
}

/// ```typescript
/// isNonEmptyYamlEntry(value: string): boolean
/// ```
pub fn is_non_empty_yaml_entry(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNonEmptyYamlEntry")
}

/// ```typescript
/// hasYamlEntries(value: unknown): boolean
/// ```
pub fn has_yaml_entries(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasYamlEntries")
}

/// ```typescript
/// callback_371_47(item)
/// ```
pub fn has_yaml_entries_callback_371_47(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_371_47")
}

/// ```typescript
/// isEmptyValue(value: unknown): boolean
/// ```
pub fn is_empty_value(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isEmptyValue")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// leadingSpaces(line: string): number
/// ```
pub fn leading_spaces(_line_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "leadingSpaces")
}

/// ```typescript
/// refusedReason(finding: Finding): string
/// ```
pub fn refused_reason(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "refusedReason")
}

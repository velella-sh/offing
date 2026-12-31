//! Scaffold for `src/fix/codemods/terraform-legacy.ts`.

const SOURCE: &str = "src/fix/codemods/terraform-legacy.ts";

/// ```typescript
/// isLegacyFinding(finding: Finding): boolean
/// ```
pub fn is_legacy_finding(_finding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLegacyFinding")
}

/// ```typescript
/// functionEdit(declaration: TerraformLegacyFunctionDeclaration): { replacement: string } | { reason: string }
/// ```
pub fn function_edit(_declaration_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "functionEdit")
}

/// ```typescript
/// interpolationEdit(declaration: TerraformInterpolationOnlyDeclaration): { replacement: string } | { reason: string }
/// ```
pub fn interpolation_edit(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "interpolationEdit")
}

/// ```typescript
/// reasonOf(declaration: TerraformLegacyDeclaration): string
/// ```
pub fn reason_of(_declaration_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reasonOf")
}

/// ```typescript
/// declarationFor(declarations: readonly TerraformLegacyDeclaration[], target: Target): TerraformLegacyDeclaration | undefined
/// ```
pub fn declaration_for(
    _declarations_1: &[serde_json::Value],
    _target_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declarationFor")
}

/// ```typescript
/// callback_86_5(declaration)
/// ```
pub fn declaration_for_callback_86_5(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_5")
}

/// ```typescript
/// callback_94_18(declaration)
/// ```
pub fn declaration_for_callback_94_18(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_18")
}

/// ```typescript
/// applyEdits(line: string, edits: readonly Edit[]): string
/// ```
pub fn apply_edits(_line_1: &str, _edits_2: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "applyEdits")
}

/// ```typescript
/// callback_102_38(left, right)
/// ```
pub fn apply_edits_callback_102_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_38")
}

/// ```typescript
/// lineEdits(line: string, declarations: readonly TerraformLegacyDeclaration[], targets: readonly Target[]): Edit[]
/// ```
pub fn line_edits(
    _line_1: &str,
    _declarations_2: &[serde_json::Value],
    _targets_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lineEdits")
}

/// ```typescript
/// callback_119_33(candidate)
/// ```
pub fn line_edits_callback_119_33(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_33")
}

/// ```typescript
/// generated(contents: string): boolean
/// ```
pub fn generated(_contents_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "generated")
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
/// callback_157_53([left], [right])
/// ```
pub fn plan_callback_157_53(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_53")
}

/// ```typescript
/// groupByPath(result: ScanResult, refuse: Refuse | undefined): Map<string, Finding[]>
/// ```
pub fn group_by_path(
    _result_1: &crate::types::ScanResult,
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupByPath")
}

/// ```typescript
/// unreachableReason(finding: Finding): string | undefined
/// ```
pub fn unreachable_reason(_finding_1: &crate::types::Finding) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "unreachableReason")
}

/// ```typescript
/// planFile(root: string, path: string, findings: readonly Finding[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _findings_3: &[crate::types::Finding],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// readTerraformSource(root: string, path: string): Promise<{ text: string } | { reason: string }>
/// ```
pub fn read_terraform_source(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readTerraformSource")
}

/// ```typescript
/// targetsIn(text: string, findings: readonly Finding[]): Target[]
/// ```
pub fn targets_in(
    _text_1: &str,
    _findings_2: &[crate::types::Finding],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "targetsIn")
}

/// ```typescript
/// callback_222_23(finding)
/// ```
pub fn targets_in_callback_222_23(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_23")
}

/// ```typescript
/// rewriteToStability(before: string, targets: readonly Target[]): string
/// ```
pub fn rewrite_to_stability(
    _before_1: &str,
    _targets_2: &[serde_json::Value],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewriteToStability")
}

/// ```typescript
/// rewritePass(text: string, targets: readonly Target[]): string | undefined
/// ```
pub fn rewrite_pass(
    _text_1: &str,
    _targets_2: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rewritePass")
}

/// ```typescript
/// callback_249_48(target)
/// ```
pub fn rewrite_pass_callback_249_48(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_249_48")
}

/// ```typescript
/// callback_250_40(target)
/// ```
pub fn rewrite_pass_callback_250_40(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_250_40")
}

/// ```typescript
/// reportRemaining(before: string, text: string, targets: readonly Target[], refuse: Refuse | undefined): void
/// ```
pub fn report_remaining(
    _before_1: &str,
    _text_2: &str,
    _targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportRemaining")
}

//! Scaffold for `src/fix/go-mod.ts`.

const SOURCE: &str = "src/fix/go-mod.ts";

/// ```typescript
/// version(value: string): string | undefined
/// ```
pub fn version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "version")
}

/// ```typescript
/// readInside(root: string, path: string): Promise<string | undefined>
/// ```
pub fn read_inside(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readInside")
}

/// ```typescript
/// dependencyProblem(root: string, path: string, contents: string, target: string): Promise<string | undefined>
/// ```
pub fn dependency_problem(
    _root_1: &str,
    _path_2: &str,
    _contents_3: &str,
    _target_4: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependencyProblem")
}

/// ```typescript
/// callback_48_48(item)
/// ```
pub fn dependency_problem_callback_48_48(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_48")
}

/// ```typescript
/// callback_68_27(item)
/// ```
pub fn dependency_problem_callback_68_27(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_27")
}

/// ```typescript
/// collectTargets(targets: Map<string, Targets>, findings: readonly Finding[], refuse?: Refuse): void
/// ```
pub fn collect_targets(
    _targets_1: &serde_json::Value,
    _findings_2: &[crate::types::Finding],
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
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
/// callback_116_59(entry)
/// ```
pub fn plan_callback_116_59(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_59")
}

/// ```typescript
/// planFile(root: string, path: string, normalized: string, findings: readonly Finding[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _normalized_3: &str,
    _findings_4: &[crate::types::Finding],
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// decline(reason: string): undefined
/// ```
pub fn plan_file_decline(_reason_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_145_34(item)
/// ```
pub fn plan_file_callback_145_34(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_34")
}

/// ```typescript
/// callback_146_41(item)
/// ```
pub fn plan_file_callback_146_41(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_41")
}

/// ```typescript
/// raisedDirectiveProblem(root: string, absolute: string, before: string, toolchain: readonly { value: string }[], normalized: string): Promise<string | undefined>
/// ```
pub fn raised_directive_problem(
    _root_1: &str,
    _absolute_2: &str,
    _before_3: &str,
    _toolchain_4: &[serde_json::Value],
    _normalized_5: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "raisedDirectiveProblem")
}

/// ```typescript
/// callback_172_22(item)
/// ```
pub fn raised_directive_problem_callback_172_22(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_22")
}

/// ```typescript
/// directiveEdits(declarations: readonly { kind: string; line: number }[], text: readonly string[], normalized: string): Map<number, string>
/// ```
pub fn directive_edits(
    _declarations_1: &[serde_json::Value],
    _text_2: &[String],
    _normalized_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "directiveEdits")
}

/// ```typescript
/// callback_184_45(item)
/// ```
pub fn directive_edits_callback_184_45(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_45")
}

/// ```typescript
/// callback_184_84(item)
/// ```
pub fn directive_edits_callback_184_84(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_84")
}

/// ```typescript
/// callback_185_16(line, index)
/// ```
pub fn directive_edits_callback_185_16(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_16")
}

/// ```typescript
/// hunkPatch(path: string, text: readonly string[], edits: ReadonlyMap<number, string>): FilePatch
/// ```
pub fn hunk_patch(
    _path_1: &str,
    _text_2: &[String],
    _edits_3: &serde_json::Value,
) -> crate::StubResult<crate::types::FilePatch> {
    crate::stub(SOURCE, "hunkPatch")
}

/// ```typescript
/// callback_199_47(line, offset)
/// ```
pub fn hunk_patch_callback_199_47(
    _line_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_47")
}

/// ```typescript
/// refuseUnchangedDirectives(findings: readonly Finding[], text: readonly string[], edits: ReadonlyMap<number, string>, refuse: Refuse | undefined): void
/// ```
pub fn refuse_unchanged_directives(
    _findings_1: &[crate::types::Finding],
    _text_2: &[String],
    _edits_3: &serde_json::Value,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseUnchangedDirectives")
}

/// ```typescript
/// refusalReason(line: string | undefined): string | undefined
/// ```
pub fn refusal_reason(_line_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalReason")
}

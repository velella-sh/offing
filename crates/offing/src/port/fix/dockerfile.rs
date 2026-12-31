//! Scaffold for `src/fix/dockerfile.ts`.

const SOURCE: &str = "src/fix/dockerfile.ts";

/// ```typescript
/// reportedImage(finding: Finding): ImageReference | undefined
/// ```
pub fn reported_image(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "reportedImage")
}

/// ```typescript
/// distroFamily(tag: string): string[] | undefined
/// ```
pub fn distro_family(_tag_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "distroFamily")
}

/// ```typescript
/// callback_75_10(part)
/// ```
pub fn distro_family_callback_75_10(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_10")
}

/// ```typescript
/// compareVersions(left: string, right: string): number
/// ```
pub fn compare_versions(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareVersions")
}

/// ```typescript
/// rewriteTarget(replacement: string | undefined, current: ImageReference): Target
/// ```
pub fn rewrite_target(
    _replacement_1: Option<&str>,
    _current_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteTarget")
}

/// ```typescript
/// callback_94_70(match)
/// ```
pub fn rewrite_target_callback_94_70(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_70")
}

/// ```typescript
/// lastingTarget(current: ImageReference, first: Target, rules: ImageRules): Target
/// ```
pub fn lasting_target(
    _current_1: &serde_json::Value,
    _first_2: &serde_json::Value,
    _rules_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lastingTarget")
}

/// ```typescript
/// release(tag: string): string
/// ```
pub fn release(_tag_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "release")
}

/// ```typescript
/// releaseTarget(current: ImageReference, target: string): Target
/// ```
pub fn release_target(
    _current_1: &serde_json::Value,
    _target_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseTarget")
}

/// ```typescript
/// nextRelease(distro: "debian" | "ubuntu", current: ImageReference): Target
/// ```
pub fn next_release(
    _distro_1: &str,
    _current_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nextRelease")
}

/// ```typescript
/// callback_169_51(row)
/// ```
pub fn next_release_callback_169_51(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_51")
}

/// ```typescript
/// published(repository: string, tag: string): boolean
/// ```
pub fn published(_repository_1: &str, _tag_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "published")
}

/// ```typescript
/// keepVariant(repository: string, release: string, suffix: string): Target
/// ```
pub fn keep_variant(
    _repository_1: &str,
    _release_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "keepVariant")
}

/// ```typescript
/// callback_190_43(value, at)
/// ```
pub fn keep_variant_callback_190_43(
    _value_1: &serde_json::Value,
    _at_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_43")
}

/// ```typescript
/// laterVariants(part: string): [name: string, change: string][]
/// ```
pub fn later_variants(_part_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "laterVariants")
}

/// ```typescript
/// callback_201_53(_, step)
/// ```
pub fn later_variants_callback_201_53(
    _unnamed_1: &serde_json::Value,
    _step_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_53")
}

/// ```typescript
/// rewriteFrom(line: string, edit: ImageEdit, pattern: RegExp): string
/// ```
pub fn rewrite_from(
    _line_1: &str,
    _edit_2: &serde_json::Value,
    _pattern_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewriteFrom")
}

/// ```typescript
/// sameImage(left: ImageReference, right: ImageReference): boolean
/// ```
pub fn same_image(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameImage")
}

/// ```typescript
/// refusalFor(finding: Finding, original: readonly string[], updated: readonly string[], lines: ReadonlyMap<number, ImageEdit>, pattern: RegExp): string | undefined
/// ```
pub fn refusal_for(
    _finding_1: &crate::types::Finding,
    _original_2: &[String],
    _updated_3: &[String],
    _lines_4: &serde_json::Value,
    _pattern_5: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalFor")
}

/// ```typescript
/// lineRefusal(line: string | undefined, edit: ImageEdit, pattern: RegExp): string | undefined
/// ```
pub fn line_refusal(
    _line_1: Option<&str>,
    _edit_2: &serde_json::Value,
    _pattern_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lineRefusal")
}

/// ```typescript
/// scheduledRuleIds(): Promise<Set<string>>
/// ```
pub fn scheduled_rule_ids() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scheduledRuleIds")
}

/// ```typescript
/// callback_294_41(prefix)
/// ```
pub fn callback_294_41(_prefix_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_294_41")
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
/// callback_300_59(entry)
/// ```
pub fn plan_callback_300_59(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_300_59")
}

/// ```typescript
/// callback_304_52([a], [b])
/// ```
pub fn plan_callback_304_52(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_304_52")
}

/// ```typescript
/// carriesImage({ detector, ruleId, location }: Finding): boolean
/// ```
pub fn carries_image(_binding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "carriesImage")
}

/// ```typescript
/// callback_317_39(prefix)
/// ```
pub fn carries_image_callback_317_39(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_39")
}

/// ```typescript
/// dockerfileTargets(findings: readonly Finding[], refuse: Refuse | undefined): Promise<Map<string, Targets>>
/// ```
pub fn dockerfile_targets(
    _findings_1: &[crate::types::Finding],
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dockerfileTargets")
}

/// ```typescript
/// editFor(finding: Finding, current: ImageReference, rules: ImageRules, refuse: Refuse | undefined): ImageEdit | undefined
/// ```
pub fn edit_for(
    _finding_1: &crate::types::Finding,
    _current_2: &serde_json::Value,
    _rules_3: &serde_json::Value,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "editFor")
}

/// ```typescript
/// planFile(root: string, path: string, { lines, findings }: Targets, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _binding_3: &serde_json::Value,
    _refuse_4: Option<&serde_json::Value>,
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
/// callback_389_57()
/// ```
pub fn plan_file_callback_389_57() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_389_57")
}

/// ```typescript
/// callback_397_34(line, index)
/// ```
pub fn plan_file_callback_397_34(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_397_34")
}

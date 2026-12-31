//! Scaffold for `src/detectors/github-actions-run-steps.ts`.

const SOURCE: &str = "src/detectors/github-actions-run-steps.ts";

/// ```typescript
/// plain(value)
/// ```
pub fn plain(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plain")
}

/// ```typescript
/// commandVersions([name = "", ...args]: string[]): Version[]
/// ```
pub fn command_versions(_binding_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "commandVersions")
}

/// ```typescript
/// callback_55_25(word)
/// ```
pub fn command_versions_callback_55_25(
    _word_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_25")
}

/// ```typescript
/// callback_63_35(word)
/// ```
pub fn command_versions_callback_63_35(
    _word_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_35")
}

/// ```typescript
/// callback_67_13(word)
/// ```
pub fn command_versions_callback_67_13(
    _word_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_13")
}

/// ```typescript
/// callback_68_10(word)
/// ```
pub fn command_versions_callback_68_10(
    _word_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_10")
}

/// ```typescript
/// callback_69_13(value)
/// ```
pub fn command_versions_callback_69_13(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_13")
}

/// ```typescript
/// callback_71_64(value)
/// ```
pub fn command_versions_callback_71_64(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_64")
}

/// ```typescript
/// optionWidth(option: string): number | undefined
/// ```
pub fn option_width(_option_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "optionWidth")
}

/// ```typescript
/// dockerImage([name, ...args]: string[]): string | undefined
/// ```
pub fn docker_image(_binding_1: &[String]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dockerImage")
}

/// ```typescript
/// lineOf(run: WorkflowRunScript, offset: number, text: string, lines: readonly string[]): number
/// ```
pub fn line_of(
    _run_1: &serde_json::Value,
    _offset_2: f64,
    _text_3: &str,
    _lines_4: &[String],
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// callback_121_33(line, index)
/// ```
pub fn line_of_callback_121_33(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_33")
}

/// ```typescript
/// judgeRunSteps(contents: string, path: string, imageRules: ImageRules, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): Promise<void>
/// ```
pub fn judge_run_steps(
    _contents_1: &str,
    _path_2: &str,
    _image_rules_3: &serde_json::Value,
    _findings_4: &[crate::types::DetectorFinding],
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeRunSteps")
}

/// ```typescript
/// callback_140_11(rule)
/// ```
pub fn judge_run_steps_callback_140_11(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_11")
}

/// ```typescript
/// callback_158_38(finding)
/// ```
pub fn judge_run_steps_callback_158_38(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_38")
}

//! Scaffold for `src/detectors/github-actions-images.ts`.

const SOURCE: &str = "src/detectors/github-actions-images.ts";

/// ```typescript
/// stepImages(job: YAMLMap, lines: LineCounter): ResolvedInput[]
/// ```
pub fn step_images(
    _job_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepImages")
}

/// ```typescript
/// callback_18_30(step)
/// ```
pub fn step_images_callback_18_30(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_30")
}

/// ```typescript
/// imageNode(value: unknown): unknown
/// ```
pub fn image_node(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "imageNode")
}

/// ```typescript
/// jobImageNodes(job: YAMLMap): unknown[]
/// ```
pub fn job_image_nodes(_job_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobImageNodes")
}

/// ```typescript
/// callback_36_46({ value })
/// ```
pub fn job_image_nodes_callback_36_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_46")
}

/// ```typescript
/// declaredImages(contents: string): ResolvedInput[]
/// ```
pub fn declared_images(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declaredImages")
}

/// ```typescript
/// callback_47_48({ value: job })
/// ```
pub fn declared_images_callback_47_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_48")
}

/// ```typescript
/// callback_57_37(node)
/// ```
pub fn declared_images_callback_47_48_callback_57_37(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_37")
}

/// ```typescript
/// judgeImage(value: string, line: number, path: string, rules: ImageRules, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[], note = ""): void
/// ```
pub fn judge_image(
    _value_1: &str,
    _line_2: f64,
    _path_3: &str,
    _rules_4: &serde_json::Value,
    _findings_5: &[crate::types::DetectorFinding],
    _unclassified_6: &[crate::types::DetectorUnclassifiedReference],
    _note_7: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeImage")
}

/// ```typescript
/// judgeJobImages(contents: string, path: string, rules: ImageRules, findings: DetectorFinding[], unclassified: DetectorUnclassifiedReference[]): void
/// ```
pub fn judge_job_images(
    _contents_1: &str,
    _path_2: &str,
    _rules_3: &serde_json::Value,
    _findings_4: &[crate::types::DetectorFinding],
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeJobImages")
}

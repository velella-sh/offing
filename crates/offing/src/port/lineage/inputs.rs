//! Scaffold for `src/lineage/inputs.ts`.

const SOURCE: &str = "src/lineage/inputs.ts";

/// ```typescript
/// findFiles(root: string): Promise<Files>
/// ```
pub fn find_files(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findFiles")
}

/// ```typescript
/// walk(prefix: string, depth: number): Promise<void>
/// ```
pub fn find_files_walk(_prefix_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_70_86()
/// ```
pub fn find_files_walk_callback_70_86() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_86")
}

/// ```typescript
/// callback_71_38(left, right)
/// ```
pub fn find_files_walk_callback_71_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_38")
}

/// ```typescript
/// readBounded(root: string, path: string): Promise<string | undefined>
/// ```
pub fn read_bounded(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readBounded")
}

/// ```typescript
/// readDocument(path: string, contents: string): Promise<LineageDocument>
/// ```
pub fn read_document(_path_1: &str, _contents_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDocument")
}

/// ```typescript
/// stringValue(map: YAMLMap, key: string): string | undefined
/// ```
pub fn string_value(_map_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stringValue")
}

/// ```typescript
/// repositoryPath(value: string): string | undefined
/// ```
pub fn repository_path(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "repositoryPath")
}

/// ```typescript
/// buildFile(inputs: YAMLMap): string | undefined
/// ```
pub fn build_file(_inputs_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "buildFile")
}

/// ```typescript
/// sourceLabel(values: string[]): { source?: string } | undefined
/// ```
pub fn source_label(_values_1: &[String]) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "sourceLabel")
}

/// ```typescript
/// callback_134_18(value)
/// ```
pub fn source_label_callback_134_18(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_18")
}

/// ```typescript
/// buildStage(inputs: YAMLMap, document: LineageDocument): number
/// ```
pub fn build_stage(
    _inputs_1: &serde_json::Value,
    _document_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "buildStage")
}

/// ```typescript
/// callback_151_33({ name })
/// ```
pub fn build_stage_callback_151_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_33")
}

/// ```typescript
/// buildsFromStep(step: YAMLMap, workflow: string, lines: LineCounter, documents: ReadonlyMap<string, LineageDocument>): ImageBuild[]
/// ```
pub fn builds_from_step(
    _step_1: &serde_json::Value,
    _workflow_2: &str,
    _lines_3: &serde_json::Value,
    _documents_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "buildsFromStep")
}

/// ```typescript
/// callback_173_14(label)
/// ```
pub fn builds_from_step_callback_173_14(
    _label_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_14")
}

/// ```typescript
/// callback_181_14(reference)
/// ```
pub fn builds_from_step_callback_181_14(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_181_14")
}

/// ```typescript
/// readBuilds(contents: string, workflow: string, documents: ReadonlyMap<string, LineageDocument>): ImageBuild[]
/// ```
pub fn read_builds(
    _contents_1: &str,
    _workflow_2: &str,
    _documents_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readBuilds")
}

/// ```typescript
/// callback_196_31({ value })
/// ```
pub fn read_builds_callback_196_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_196_31")
}

/// ```typescript
/// callback_199_34(step)
/// ```
pub fn read_builds_callback_196_31_callback_199_34(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_34")
}

/// ```typescript
/// readLineageInputs(root: string): Promise<LineageInputs>
/// ```
pub fn read_lineage_inputs(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readLineageInputs")
}

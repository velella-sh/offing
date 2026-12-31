//! Scaffold for `src/drift/nodejs.ts`.

const SOURCE: &str = "src/drift/nodejs.ts";

/// ```typescript
/// fileKind(name: string, directory: string): NodeFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// nodeFiles(root: string): Promise<NodeFile[]>
/// ```
pub fn node_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodeFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn node_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_112_38(left, right)
/// ```
pub fn node_files_walk_callback_112_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_38")
}

/// ```typescript
/// resolveVersion(value: string): Resolved
/// ```
pub fn resolve_version(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveVersion")
}

/// ```typescript
/// resolveTag(tag: string): Resolved & { variant?: string }
/// ```
pub fn resolve_tag(_tag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveTag")
}

/// ```typescript
/// releaseFromDevcontainerTag(tag: string): Resolved
/// ```
pub fn release_from_devcontainer_tag(_tag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseFromDevcontainerTag")
}

/// ```typescript
/// resolveFloor(range: string): Resolved
/// ```
pub fn resolve_floor(_range_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveFloor")
}

/// ```typescript
/// makePin(path: string, line: number, source: string, raw: string, kind: "pin" | "floor", resolved: Resolved, group?: string): RuntimePin
/// ```
pub fn make_pin(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _raw_4: &str,
    _kind_5: &str,
    _resolved_6: &serde_json::Value,
    _group_7: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makePin")
}

/// ```typescript
/// collectVersionFile(contents: string, path: string, source: string, pins: RuntimePin[]): void
/// ```
pub fn collect_version_file(
    _contents_1: &str,
    _path_2: &str,
    _source_3: &str,
    _pins_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectVersionFile")
}

/// ```typescript
/// collectToolVersions(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_tool_versions(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectToolVersions")
}

/// ```typescript
/// callback_229_43(value)
/// ```
pub fn collect_tool_versions_callback_229_43(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_229_43")
}

/// ```typescript
/// textOf(value: unknown): string | undefined
/// ```
pub fn text_of(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textOf")
}

/// ```typescript
/// manifestField(contents: string, section: string, field: string): ManifestField | undefined
/// ```
pub fn manifest_field(
    _contents_1: &str,
    _section_2: &str,
    _field_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "manifestField")
}

/// ```typescript
/// collectManifest(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_manifest(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectManifest")
}

/// ```typescript
/// devEngineVersions(contents: string): ManifestField[]
/// ```
pub fn dev_engine_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "devEngineVersions")
}

/// ```typescript
/// callback_295_65(entry)
/// ```
pub fn dev_engine_versions_callback_295_65(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_295_65")
}

/// ```typescript
/// isNodeImage(reference: ImageReference): boolean
/// ```
pub fn is_node_image(_reference_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNodeImage")
}

/// ```typescript
/// isDevcontainerNodeImage(reference: ImageReference): boolean
/// ```
pub fn is_devcontainer_node_image(_reference_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDevcontainerNodeImage")
}

/// ```typescript
/// imagePin(path: string, line: number, source: string, value: string): RuntimePin | undefined
/// ```
pub fn image_pin(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _value_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "imagePin")
}

/// ```typescript
/// imagePins(references: ReadonlyArray<{ value: string; line: number }>, source: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn image_pins(
    _references_1: &[serde_json::Value],
    _source_2: &str,
    _path_3: &str,
    _pins_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "imagePins")
}

/// ```typescript
/// collectDockerfile(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_dockerfile(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDockerfile")
}

/// ```typescript
/// callback_368_26(name)
/// ```
pub fn collect_dockerfile_callback_368_26(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_368_26")
}

/// ```typescript
/// lineAt(contents: string, index: number): number
/// ```
pub fn line_at(_contents_1: &str, _index_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// nodeFeatureVersions(contents: string): Array<{ value: string; line: number }>
/// ```
pub fn node_feature_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodeFeatureVersions")
}

/// ```typescript
/// collectDevcontainer(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_devcontainer(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDevcontainer")
}

/// ```typescript
/// matrixLines(contents: string): Set<number>
/// ```
pub fn matrix_lines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matrixLines")
}

/// ```typescript
/// collectWorkflow(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_workflow(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectWorkflow")
}

/// ```typescript
/// azureContainerImages(contents: string): Array<{ value: string; line: number }>
/// ```
pub fn azure_container_images(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "azureContainerImages")
}

/// ```typescript
/// add(node: unknown): void
/// ```
pub fn azure_container_images_add(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// jobs(node: unknown): void
/// ```
pub fn azure_container_images_jobs(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "jobs")
}

/// ```typescript
/// alignVersionFile(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_version_file(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignVersionFile")
}

/// ```typescript
/// alignImage(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_image(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignImage")
}

/// ```typescript
/// align(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "align")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

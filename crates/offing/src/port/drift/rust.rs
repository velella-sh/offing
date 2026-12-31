//! Scaffold for `src/drift/rust.ts`.

const SOURCE: &str = "src/drift/rust.ts";

/// ```typescript
/// matches(name)
/// ```
pub fn matches(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name)
/// ```
pub fn matches_2(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name)
/// ```
pub fn matches_3(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name)
/// ```
pub fn matches_4(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name)
/// ```
pub fn matches_5(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name)
/// ```
pub fn matches_6(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name, directory)
/// ```
pub fn matches_7(
    _name_1: &serde_json::Value,
    _directory_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(name, directory)
/// ```
pub fn matches_8(
    _name_1: &serde_json::Value,
    _directory_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// fileKind(name: string, directory: string): RepositoryFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// repositoryFiles(root: string): Promise<RepositoryFile[]>
/// ```
pub fn repository_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn repository_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_99_38(left, right)
/// ```
pub fn repository_files_walk_callback_99_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_38")
}

/// ```typescript
/// releaseParts(value: string): { release: string; suffix: string } | undefined
/// ```
pub fn release_parts(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "releaseParts")
}

/// ```typescript
/// unresolvedReason(value: string): string
/// ```
pub fn unresolved_reason(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unresolvedReason")
}

/// ```typescript
/// versionPin(path: string, line: number, source: string, raw: string, kind: "pin" | "floor"): RuntimePin
/// ```
pub fn version_pin(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _raw_4: &str,
    _kind_5: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "versionPin")
}

/// ```typescript
/// rustImageTag(value: string): { tag?: string } | undefined
/// ```
pub fn rust_image_tag(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rustImageTag")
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
/// textOf(node: unknown): string | undefined
/// ```
pub fn text_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textOf")
}

/// ```typescript
/// imageValue(node: unknown, lineOf: LineOf): ImageValue | undefined
/// ```
pub fn image_value(
    _node_1: &serde_json::Value,
    _line_of_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "imageValue")
}

/// ```typescript
/// containerImagePin(path: string, node: unknown, source: string, lineOf: LineOf): RuntimePin[]
/// ```
pub fn container_image_pin(
    _path_1: &str,
    _node_2: &serde_json::Value,
    _source_3: &str,
    _line_of_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "containerImagePin")
}

/// ```typescript
/// dtolnayRefPin(path: string, usesNode: unknown, version: string | undefined, lineOf: LineOf): RuntimePin[]
/// ```
pub fn dtolnay_ref_pin(
    _path_1: &str,
    _uses_node_2: &serde_json::Value,
    _version_3: Option<&str>,
    _line_of_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dtolnayRefPin")
}

/// ```typescript
/// toolchainInputPins(path: string, step: unknown, dtolnay: boolean, lineOf: LineOf): RuntimePin[]
/// ```
pub fn toolchain_input_pins(
    _path_1: &str,
    _step_2: &serde_json::Value,
    _dtolnay_3: bool,
    _line_of_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "toolchainInputPins")
}

/// ```typescript
/// stepPins(path: string, step: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn step_pins(
    _path_1: &str,
    _step_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepPins")
}

/// ```typescript
/// jobPins(path: string, jobs: YAMLMap, lineOf: LineOf): RuntimePin[]
/// ```
pub fn job_pins(
    _path_1: &str,
    _jobs_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobPins")
}

/// ```typescript
/// workflowPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn workflow_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowPins")
}

/// ```typescript
/// lineOf(node)
/// ```
pub fn workflow_pins_line_of(_node_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// azureContainerImages(contents: string): ImageValue[]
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
/// toolVersionsPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn tool_versions_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "toolVersionsPins")
}

/// ```typescript
/// channel(source: string, path: string, contents: string): RuntimePin[]
/// ```
pub fn channel(
    _source_1: &str,
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "channel")
}

/// ```typescript
/// callback_328_43(declaration)
/// ```
pub fn channel_callback_328_43(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_328_43")
}

/// ```typescript
/// cargoPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn cargo_pins(_path_1: &str, _contents_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "cargoPins")
}

/// ```typescript
/// dockerfilePins(path: string, contents: string, absolute: string): RuntimePin[]
/// ```
pub fn dockerfile_pins(
    _path_1: &str,
    _contents_2: &str,
    _absolute_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dockerfilePins")
}

/// ```typescript
/// imagePins(path: string, source: string, items: readonly ImageValue[]): RuntimePin[]
/// ```
pub fn image_pins(
    _path_1: &str,
    _source_2: &str,
    _items_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "imagePins")
}

/// ```typescript
/// circleciPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn circleci_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "circleciPins")
}

/// ```typescript
/// toolchain(path, contents, absolute)
/// ```
pub fn toolchain(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
    _absolute_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toolchain")
}

/// ```typescript
/// gitlab(path, contents)
/// ```
pub fn gitlab(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlab")
}

/// ```typescript
/// azure(path, contents)
/// ```
pub fn azure(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "azure")
}

/// ```typescript
/// readText(path: string): Promise<string | undefined>
/// ```
pub fn read_text(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// alignImage(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_image(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignImage")
}

/// ```typescript
/// alignChannel(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_channel(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignChannel")
}

/// ```typescript
/// alignToolchainFile(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_toolchain_file(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolchainFile")
}

/// ```typescript
/// alignToolVersions(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_tool_versions(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolVersions")
}

/// ```typescript
/// alignDtolnayRef(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_dtolnay_ref(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignDtolnayRef")
}

/// ```typescript
/// alignToolchainInput(lineText: string, version: string, suffix: string): string | undefined
/// ```
pub fn align_toolchain_input(
    _line_text_1: &str,
    _version_2: &str,
    _suffix_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolchainInput")
}

/// ```typescript
/// appliesTo(source, lineText)
/// ```
pub fn applies_to(
    _source_1: &serde_json::Value,
    _line_text_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to_2(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to_3(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to_4(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to_5(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to_6(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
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
/// callback_463_33(entry)
/// ```
pub fn align_callback_463_33(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_463_33")
}

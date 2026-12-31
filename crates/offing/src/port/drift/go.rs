//! Scaffold for `src/drift/go.ts`.

const SOURCE: &str = "src/drift/go.ts";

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
/// matches(name)
/// ```
pub fn matches_7(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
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
/// matches(name, directory)
/// ```
pub fn matches_9(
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
/// callback_94_38(left, right)
/// ```
pub fn repository_files_walk_callback_94_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_38")
}

/// ```typescript
/// releaseFromVersion(value: string): string | undefined
/// ```
pub fn release_from_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "releaseFromVersion")
}

/// ```typescript
/// releaseFromDockerTag(tag: string): { release?: string; variant: string }
/// ```
pub fn release_from_docker_tag(_tag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseFromDockerTag")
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
/// golangImageTag(value: string): { tag?: string } | undefined
/// ```
pub fn golang_image_tag(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "golangImageTag")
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
/// jobSetupGoPins(path: string, job: { value?: unknown }, lineOf: LineOf): RuntimePin[]
/// ```
pub fn job_setup_go_pins(
    _path_1: &str,
    _job_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobSetupGoPins")
}

/// ```typescript
/// setupGoStepPins(path: string, step: unknown, matrix: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn setup_go_step_pins(
    _path_1: &str,
    _step_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _line_of_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupGoStepPins")
}

/// ```typescript
/// goVersionPins(path: string, version: unknown, matrix: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn go_version_pins(
    _path_1: &str,
    _version_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _line_of_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goVersionPins")
}

/// ```typescript
/// goVersionFilePins(path: string, versionFile: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn go_version_file_pins(
    _path_1: &str,
    _version_file_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goVersionFilePins")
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
/// versionFilePins(path: string, contents: string): RuntimePin[]
/// ```
pub fn version_file_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "versionFilePins")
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
/// alignToolchainLine(lineText: string, version: string): string | undefined
/// ```
pub fn align_toolchain_line(
    _line_text_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolchainLine")
}

/// ```typescript
/// alignGoVersionLine(lineText: string, version: string): string | undefined
/// ```
pub fn align_go_version_line(
    _line_text_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignGoVersionLine")
}

/// ```typescript
/// alignToolVersionsLine(lineText: string, version: string): string | undefined
/// ```
pub fn align_tool_versions_line(
    _line_text_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolVersionsLine")
}

/// ```typescript
/// alignGolangFrom(lineText: string, version: string): string | undefined
/// ```
pub fn align_golang_from(
    _line_text_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignGolangFrom")
}

/// ```typescript
/// alignSetupGoLine(lineText: string, version: string): string | undefined
/// ```
pub fn align_setup_go_line(
    _line_text_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupGoLine")
}

/// ```typescript
/// appliesTo(source)
/// ```
pub fn applies_to(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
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
/// callback_383_36(entry)
/// ```
pub fn align_callback_383_36(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_383_36")
}

/// ```typescript
/// "go-mod"(path, contents)
/// ```
pub fn go_mod(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"go-mod\"")
}

/// ```typescript
/// "go-work"(path, contents)
/// ```
pub fn go_work(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"go-work\"")
}

/// ```typescript
/// "go-version"(path, contents)
/// ```
pub fn go_version(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"go-version\"")
}

/// ```typescript
/// "tool-versions"(path, contents)
/// ```
pub fn tool_versions(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"tool-versions\"")
}

/// ```typescript
/// dockerfile(path, contents, absolute)
/// ```
pub fn dockerfile(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
    _absolute_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dockerfile")
}

/// ```typescript
/// workflow(path, contents)
/// ```
pub fn workflow(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflow")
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
/// circleci(path, contents)
/// ```
pub fn circleci(
    _path_1: &serde_json::Value,
    _contents_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "circleci")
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
/// declarationPins(path: string, source: string, declarations: readonly (GoModDeclaration | GoWorkDeclaration)[]): RuntimePin[]
/// ```
pub fn declaration_pins(
    _path_1: &str,
    _source_2: &str,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declarationPins")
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
/// imagePins(path: string, source: string, items: readonly { line: number; value: string }[]): RuntimePin[]
/// ```
pub fn image_pins(
    _path_1: &str,
    _source_2: &str,
    _items_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "imagePins")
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

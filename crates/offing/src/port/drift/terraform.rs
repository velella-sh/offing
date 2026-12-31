//! Scaffold for `src/drift/terraform.ts`.

const SOURCE: &str = "src/drift/terraform.ts";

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
/// callback_98_38(left, right)
/// ```
pub fn repository_files_walk_callback_98_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_38")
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
/// newerRelease(a: string, b: string): string
/// ```
pub fn newer_release(_a_1: &str, _b_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "newerRelease")
}

/// ```typescript
/// versionPin(path: string, scope: string, line: number, source: string, raw: string, kind: "pin" | "floor"): RuntimePin
/// ```
pub fn version_pin(
    _path_1: &str,
    _scope_2: &str,
    _line_3: f64,
    _source_4: &str,
    _raw_5: &str,
    _kind_6: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "versionPin")
}

/// ```typescript
/// terraformImageTag(value: string): { tag?: string } | undefined
/// ```
pub fn terraform_image_tag(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "terraformImageTag")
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
/// constraintParts(value: string): ConstraintPart[] | undefined
/// ```
pub fn constraint_parts(_value_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "constraintParts")
}

/// ```typescript
/// constraintPin(path: string, scope: string, line: number, raw: string, kind: "pin" | "floor", release: string | undefined, unresolved: string | undefined): RuntimePin
/// ```
pub fn constraint_pin(
    _path_1: &str,
    _scope_2: &str,
    _line_3: f64,
    _raw_4: &str,
    _kind_5: &str,
    _release_6: Option<&str>,
    _unresolved_7: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "constraintPin")
}

/// ```typescript
/// selectsOneLine(part: ConstraintPart): boolean
/// ```
pub fn selects_one_line(_part_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "selectsOneLine")
}

/// ```typescript
/// singleConstraintPin(path: string, scope: string, line: number, value: string, parts: readonly ConstraintPart[]): RuntimePin | undefined
/// ```
pub fn single_constraint_pin(
    _path_1: &str,
    _scope_2: &str,
    _line_3: f64,
    _value_4: &str,
    _parts_5: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "singleConstraintPin")
}

/// ```typescript
/// greatestLowerBound(parts: readonly ConstraintPart[]): string | undefined
/// ```
pub fn greatest_lower_bound(_parts_1: &[serde_json::Value]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "greatestLowerBound")
}

/// ```typescript
/// requiredVersionPin(path: string, scope: string, line: number, value: string): RuntimePin
/// ```
pub fn required_version_pin(
    _path_1: &str,
    _scope_2: &str,
    _line_3: f64,
    _value_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requiredVersionPin")
}

/// ```typescript
/// textOf(node: unknown): string | undefined
/// ```
pub fn text_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textOf")
}

/// ```typescript
/// containerImagePin(path: string, node: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn container_image_pin(
    _path_1: &str,
    _node_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "containerImagePin")
}

/// ```typescript
/// jobContainerPins(path: string, job: YAMLMap, lineOf: LineOf): RuntimePin[]
/// ```
pub fn job_container_pins(
    _path_1: &str,
    _job_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobContainerPins")
}

/// ```typescript
/// setupTerraformPins(path: string, step: unknown, lineOf: LineOf): RuntimePin[]
/// ```
pub fn setup_terraform_pins(
    _path_1: &str,
    _step_2: &serde_json::Value,
    _line_of_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupTerraformPins")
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
/// firstEntry(contents: string): { text: string; line: number } | undefined
/// ```
pub fn first_entry(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstEntry")
}

/// ```typescript
/// terraformVersionFilePins(path: string, scope: string, contents: string): RuntimePin[]
/// ```
pub fn terraform_version_file_pins(
    _path_1: &str,
    _scope_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "terraformVersionFilePins")
}

/// ```typescript
/// callback_404_29(declaration)
/// ```
pub fn terraform_version_file_pins_callback_404_29(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_404_29")
}

/// ```typescript
/// callback_412_13(raw)
/// ```
pub fn terraform_version_file_pins_callback_412_13(
    _raw_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_412_13")
}

/// ```typescript
/// toolVersionsPins(path: string, scope: string, contents: string): RuntimePin[]
/// ```
pub fn tool_versions_pins(
    _path_1: &str,
    _scope_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "toolVersionsPins")
}

/// ```typescript
/// callback_430_29(declaration)
/// ```
pub fn tool_versions_pins_callback_430_29(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_430_29")
}

/// ```typescript
/// alignVersionFile(_pin: RuntimePin, lineText: string, full: string): string | undefined
/// ```
pub fn align_version_file(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _full_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignVersionFile")
}

/// ```typescript
/// alignToolVersions(_pin: RuntimePin, lineText: string, full: string): string | undefined
/// ```
pub fn align_tool_versions(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _full_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolVersions")
}

/// ```typescript
/// alignSetupTerraform(_pin: RuntimePin, lineText: string, full: string): string | undefined
/// ```
pub fn align_setup_terraform(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _full_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupTerraform")
}

/// ```typescript
/// alignFromLine(_pin: RuntimePin, lineText: string, full: string): string | undefined
/// ```
pub fn align_from_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _full_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignFromLine")
}

/// ```typescript
/// alignRequiredVersion(pin: RuntimePin, lineText: string, full: string): string | undefined
/// ```
pub fn align_required_version(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _full_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignRequiredVersion")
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
/// callback_512_33(entry)
/// ```
pub fn align_callback_512_33(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_512_33")
}

/// ```typescript
/// scopeOf(root: string, path: string): string
/// ```
pub fn scope_of(_root_1: &str, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scopeOf")
}

/// ```typescript
/// tfPins(path: string, scope: string, contents: string): RuntimePin[]
/// ```
pub fn tf_pins(
    _path_1: &str,
    _scope_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "tfPins")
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
/// imagePins(path: string, source: string, items: readonly { value: string; line: number }[]): RuntimePin[]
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
/// dockerfile(path, _scope, contents, absolute)
/// ```
pub fn dockerfile(
    _path_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _absolute_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dockerfile")
}

/// ```typescript
/// workflow(path, _scope, contents)
/// ```
pub fn workflow(
    _path_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflow")
}

/// ```typescript
/// gitlab(path, _scope, contents)
/// ```
pub fn gitlab(
    _path_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlab")
}

/// ```typescript
/// circleci(path, _scope, contents)
/// ```
pub fn circleci(
    _path_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "circleci")
}

/// ```typescript
/// azure(path, _scope, contents)
/// ```
pub fn azure(
    _path_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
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

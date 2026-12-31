//! Scaffold for `src/drift/dotnet.ts`.

const SOURCE: &str = "src/drift/dotnet.ts";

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
/// matches(name, directory)
/// ```
pub fn matches_5(
    _name_1: &serde_json::Value,
    _directory_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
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
/// visit(directory: string, depth: number): Promise<void>
/// ```
pub fn repository_files_visit(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// callback_114_38(left, right)
/// ```
pub fn repository_files_visit_callback_114_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_38")
}

/// ```typescript
/// releasePair(major: string, minor: string | undefined): Resolved
/// ```
pub fn release_pair(
    _major_1: &str,
    _minor_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releasePair")
}

/// ```typescript
/// resolveVersion(value: string): Resolved
/// ```
pub fn resolve_version(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveVersion")
}

/// ```typescript
/// resolveTag(tag: string | undefined): Resolved
/// ```
pub fn resolve_tag(_tag_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveTag")
}

/// ```typescript
/// resolveTargetFramework(moniker: string): Resolved
/// ```
pub fn resolve_target_framework(_moniker_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveTargetFramework")
}

/// ```typescript
/// addPin(pins: RuntimePin[], path: string, line: number, source: string, raw: string, resolved: Resolved, group?: string): void
/// ```
pub fn add_pin(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _line_3: f64,
    _source_4: &str,
    _raw_5: &str,
    _resolved_6: &serde_json::Value,
    _group_7: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addPin")
}

/// ```typescript
/// collectGlobalJson(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_global_json(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGlobalJson")
}

/// ```typescript
/// multiTargetLines(contents: string): Set<number>
/// ```
pub fn multi_target_lines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "multiTargetLines")
}

/// ```typescript
/// collectMsbuild(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_msbuild(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectMsbuild")
}

/// ```typescript
/// isDotnetImage(reference: ImageReference): boolean
/// ```
pub fn is_dotnet_image(_reference_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDotnetImage")
}

/// ```typescript
/// namesDotnetImage(value: string): boolean
/// ```
pub fn names_dotnet_image(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "namesDotnetImage")
}

/// ```typescript
/// imagePin(pins: RuntimePin[], path: string, line: number, source: string, value: string): void
/// ```
pub fn image_pin(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _line_3: f64,
    _source_4: &str,
    _value_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "imagePin")
}

/// ```typescript
/// collectDockerfile(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_dockerfile(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDockerfile")
}

/// ```typescript
/// collectWorkflow(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_workflow(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectWorkflow")
}

/// ```typescript
/// collectGitlab(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_gitlab(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGitlab")
}

/// ```typescript
/// collectCircleci(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_circleci(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectCircleci")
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
/// addJobs(node: unknown): void
/// ```
pub fn azure_container_images_add_jobs(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addJobs")
}

/// ```typescript
/// collectAzure(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_azure(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectAzure")
}

/// ```typescript
/// alignMoniker(current: string, release: string): string | undefined
/// ```
pub fn align_moniker(_current_1: &str, _release_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignMoniker")
}

/// ```typescript
/// alignGlobalJson(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_global_json(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignGlobalJson")
}

/// ```typescript
/// alignTargetFramework(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_target_framework(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignTargetFramework")
}

/// ```typescript
/// alignFromLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_from_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignFromLine")
}

/// ```typescript
/// alignSetupDotnet(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_setup_dotnet(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupDotnet")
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
/// callback_416_33(entry)
/// ```
pub fn align_callback_416_33(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_416_33")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

//! Scaffold for `src/drift/php.ts`.

const SOURCE: &str = "src/drift/php.ts";

/// ```typescript
/// fileKind(name: string, directory: string): PhpFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// phpFiles(root: string): Promise<PhpFile[]>
/// ```
pub fn php_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn php_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_102_38(left, right)
/// ```
pub fn php_files_walk_callback_102_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_38")
}

/// ```typescript
/// releaseOf(value: string): string | undefined
/// ```
pub fn release_of(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "releaseOf")
}

/// ```typescript
/// floorRelease(value: string): string | undefined
/// ```
pub fn floor_release(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "floorRelease")
}

/// ```typescript
/// resolvedVersion(value: string): Resolved
/// ```
pub fn resolved_version(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolvedVersion")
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
/// collectPhpVersion(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_php_version(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPhpVersion")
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
/// collectComposerJson(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_composer_json(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectComposerJson")
}

/// ```typescript
/// collectComposerLock(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_composer_lock(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectComposerLock")
}

/// ```typescript
/// isPhpImage(image: ImageReference): boolean
/// ```
pub fn is_php_image(_image_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPhpImage")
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
/// textOf(node: unknown): string | undefined
/// ```
pub fn text_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textOf")
}

/// ```typescript
/// phpNodeLine(counter: LineCounter, node: unknown): number
/// ```
pub fn php_node_line(
    _counter_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "phpNodeLine")
}

/// ```typescript
/// addSetupPhpVersion(versions: SetupPhpVersion[], node: unknown, counter: LineCounter, matrix: boolean): void
/// ```
pub fn add_setup_php_version(
    _versions_1: &[serde_json::Value],
    _node_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
    _matrix_4: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addSetupPhpVersion")
}

/// ```typescript
/// appendPhpVersionsOfStep(versions: SetupPhpVersion[], step: YAMLMap, matrix: unknown, counter: LineCounter): void
/// ```
pub fn append_php_versions_of_step(
    _versions_1: &[serde_json::Value],
    _step_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _counter_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendPhpVersionsOfStep")
}

/// ```typescript
/// appendPhpVersionsOfJob(versions: SetupPhpVersion[], job: YAMLMap, counter: LineCounter): void
/// ```
pub fn append_php_versions_of_job(
    _versions_1: &[serde_json::Value],
    _job_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendPhpVersionsOfJob")
}

/// ```typescript
/// setupPhpVersions(contents: string): SetupPhpVersion[]
/// ```
pub fn setup_php_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupPhpVersions")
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
/// alignTag(tag: string, release: string): string | undefined
/// ```
pub fn align_tag(_tag_1: &str, _release_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignTag")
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
/// alignCiImage(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_ci_image(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignCiImage")
}

/// ```typescript
/// alignComposerPlatform(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_composer_platform(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignComposerPlatform")
}

/// ```typescript
/// alignPhpVersionLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_php_version_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignPhpVersionLine")
}

/// ```typescript
/// alignToolVersionsLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_tool_versions_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolVersionsLine")
}

/// ```typescript
/// alignSetupPhpLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_setup_php_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupPhpLine")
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

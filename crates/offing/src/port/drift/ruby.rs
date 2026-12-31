//! Scaffold for `src/drift/ruby.ts`.

const SOURCE: &str = "src/drift/ruby.ts";

/// ```typescript
/// fileKind(name: string, directory: string): RubyFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// rubyFiles(root: string): Promise<RubyFile[]>
/// ```
pub fn ruby_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rubyFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn ruby_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_106_38(left, right)
/// ```
pub fn ruby_files_walk_callback_106_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_38")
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
/// makePin(path: string, line: number, source: string, raw: string, kind: "pin" | "floor", release: string | undefined, unresolved?: string): RuntimePin
/// ```
pub fn make_pin(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _raw_4: &str,
    _kind_5: &str,
    _release_6: Option<&str>,
    _unresolved_7: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makePin")
}

/// ```typescript
/// collectRubyVersion(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_ruby_version(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectRubyVersion")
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
/// collectGemfile(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_gemfile(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGemfile")
}

/// ```typescript
/// collectGemfileLock(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_gemfile_lock(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGemfileLock")
}

/// ```typescript
/// callback_242_58(declaration)
/// ```
pub fn collect_gemfile_lock_callback_242_58(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_242_58")
}

/// ```typescript
/// collectGemspec(contents: string, path: string, pins: RuntimePin[]): void
/// ```
pub fn collect_gemspec(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGemspec")
}

/// ```typescript
/// isRubyImage(image: ImageReference): boolean
/// ```
pub fn is_ruby_image(_image_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRubyImage")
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
/// rubyNodeLine(counter: LineCounter, node: unknown): number
/// ```
pub fn ruby_node_line(
    _counter_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "rubyNodeLine")
}

/// ```typescript
/// addSetupRubyVersion(versions: SetupRubyVersion[], node: unknown, counter: LineCounter, group?: string): void
/// ```
pub fn add_setup_ruby_version(
    _versions_1: &[serde_json::Value],
    _node_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
    _group_4: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addSetupRubyVersion")
}

/// ```typescript
/// appendRubyVersionsOfStep(versions: SetupRubyVersion[], step: YAMLMap, matrix: unknown, counter: LineCounter): void
/// ```
pub fn append_ruby_versions_of_step(
    _versions_1: &[serde_json::Value],
    _step_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _counter_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendRubyVersionsOfStep")
}

/// ```typescript
/// appendRubyVersionsOfJob(versions: SetupRubyVersion[], job: YAMLMap, counter: LineCounter): void
/// ```
pub fn append_ruby_versions_of_job(
    _versions_1: &[serde_json::Value],
    _job_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendRubyVersionsOfJob")
}

/// ```typescript
/// setupRubyVersions(contents: string): SetupRubyVersion[]
/// ```
pub fn setup_ruby_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupRubyVersions")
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
/// alignRubyVersionLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_ruby_version_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignRubyVersionLine")
}

/// ```typescript
/// alignToolVersionsLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_tool_versions_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignToolVersionsLine")
}

/// ```typescript
/// alignGemfileLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_gemfile_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignGemfileLine")
}

/// ```typescript
/// alignDockerfileRunLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_dockerfile_run_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignDockerfileRunLine")
}

/// ```typescript
/// alignSetupRubyLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_setup_ruby_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupRubyLine")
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

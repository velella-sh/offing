//! Scaffold for `src/drift/python.ts`.

const SOURCE: &str = "src/drift/python.ts";

/// ```typescript
/// resolvePython(value: string): Resolved
/// ```
pub fn resolve_python(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolvePython")
}

/// ```typescript
/// resolveFloor(constraint: string): Resolved
/// ```
pub fn resolve_floor(_constraint_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveFloor")
}

/// ```typescript
/// resolveTag(tag: string | undefined): Resolved
/// ```
pub fn resolve_tag(_tag_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveTag")
}

/// ```typescript
/// isPythonImage(reference: ImageReference, names: ReadonlySet<string> = PYTHON_CI_IMAGES): boolean
/// ```
pub fn is_python_image(
    _reference_1: &serde_json::Value,
    _names_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPythonImage")
}

/// ```typescript
/// namesPythonImage(value: string): boolean
/// ```
pub fn names_python_image(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "namesPythonImage")
}

/// ```typescript
/// addPin(pins: RuntimePin[], path: string, line: number, source: string, raw: string, kind: "pin" | "floor", resolved: Resolved, group?: string): void
/// ```
#[allow(clippy::too_many_arguments)]
pub fn add_pin(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _line_3: f64,
    _source_4: &str,
    _raw_5: &str,
    _kind_6: &str,
    _resolved_7: &serde_json::Value,
    _group_8: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addPin")
}

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// walk(root: string): Promise<string[]>
/// ```
pub fn walk(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// visit(directory: string, depth: number): Promise<void>
/// ```
pub fn walk_visit(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// callback_141_38(left, right)
/// ```
pub fn walk_visit_callback_141_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_38")
}

/// ```typescript
/// tomlLine(lines: readonly string[], section: string, key: string): number | undefined
/// ```
pub fn toml_line(
    _lines_1: &[String],
    _section_2: &str,
    _key_3: &str,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "tomlLine")
}

/// ```typescript
/// iniValue(lines: readonly string[], section: string, key: string): { line: number; value: string } | undefined
/// ```
pub fn ini_value(
    _lines_1: &[String],
    _section_2: &str,
    _key_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "iniValue")
}

/// ```typescript
/// callback_199_47(part)
/// ```
pub fn ini_value_callback_199_47(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_47")
}

/// ```typescript
/// collectToolVersionsEntries(pins: RuntimePin[], path: string, lines: readonly string[]): void
/// ```
pub fn collect_tool_versions_entries(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _lines_3: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectToolVersionsEntries")
}

/// ```typescript
/// collectPythonVersionFile(pins: RuntimePin[], path: string, lines: readonly string[]): void
/// ```
pub fn collect_python_version_file(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _lines_3: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPythonVersionFile")
}

/// ```typescript
/// collectRuntimeTxt(pins: RuntimePin[], path: string, lines: readonly string[]): void
/// ```
pub fn collect_runtime_txt(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _lines_3: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectRuntimeTxt")
}

/// ```typescript
/// collectPipfile(pins: RuntimePin[], path: string, contents: string, lines: readonly string[]): void
/// ```
pub fn collect_pipfile(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
    _lines_4: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPipfile")
}

/// ```typescript
/// collectPyprojectRequires(pins: RuntimePin[], path: string, document: Record<string, unknown>, lines: readonly string[]): void
/// ```
pub fn collect_pyproject_requires(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _document_3: &serde_json::Value,
    _lines_4: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPyprojectRequires")
}

/// ```typescript
/// collectPoetryPython(pins: RuntimePin[], path: string, document: Record<string, unknown>, lines: readonly string[]): void
/// ```
pub fn collect_poetry_python(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _document_3: &serde_json::Value,
    _lines_4: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPoetryPython")
}

/// ```typescript
/// collectPyprojectToml(pins: RuntimePin[], path: string, contents: string, lines: readonly string[]): void
/// ```
pub fn collect_pyproject_toml(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
    _lines_4: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPyprojectToml")
}

/// ```typescript
/// collectSetupCfg(pins: RuntimePin[], path: string, lines: readonly string[]): void
/// ```
pub fn collect_setup_cfg(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _lines_3: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectSetupCfg")
}

/// ```typescript
/// collectSetupPy(pins: RuntimePin[], path: string, lines: readonly string[]): void
/// ```
pub fn collect_setup_py(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _lines_3: &[String],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectSetupPy")
}

/// ```typescript
/// ".python-version"(pins, path, _contents, lines)
/// ```
pub fn python_version(
    _pins_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\".python-version\"")
}

/// ```typescript
/// ".tool-versions"(pins, path, _contents, lines)
/// ```
pub fn tool_versions(
    _pins_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\".tool-versions\"")
}

/// ```typescript
/// "runtime.txt"(pins, path, _contents, lines)
/// ```
pub fn runtime_txt(
    _pins_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"runtime.txt\"")
}

/// ```typescript
/// "setup.cfg"(pins, path, _contents, lines)
/// ```
pub fn setup_cfg(
    _pins_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"setup.cfg\"")
}

/// ```typescript
/// "setup.py"(pins, path, _contents, lines)
/// ```
pub fn setup_py(
    _pins_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"setup.py\"")
}

/// ```typescript
/// collectRootFiles(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_root_files(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectRootFiles")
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
/// nodeLine(counter: LineCounter, node: unknown): number
/// ```
pub fn node_line(
    _counter_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "nodeLine")
}

/// ```typescript
/// nodeText(node: unknown): string | undefined
/// ```
pub fn node_text(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nodeText")
}

/// ```typescript
/// matrixVersions(counter: LineCounter, list: YAMLSeq, key: string): SetupVersion[]
/// ```
pub fn matrix_versions(
    _counter_1: &serde_json::Value,
    _list_2: &serde_json::Value,
    _key_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matrixVersions")
}

/// ```typescript
/// stepVersions(counter: LineCounter, step: YAMLMap, matrix: unknown): SetupVersion[]
/// ```
pub fn step_versions(
    _counter_1: &serde_json::Value,
    _step_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepVersions")
}

/// ```typescript
/// setupPythonVersions(contents: string): SetupVersion[]
/// ```
pub fn setup_python_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupPythonVersions")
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
/// callback_455_35(item)
/// ```
pub fn collect_circleci_callback_455_35(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_455_35")
}

/// ```typescript
/// collectConda(pins: RuntimePin[], path: string, contents: string): void
/// ```
pub fn collect_conda(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _contents_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectConda")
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
/// addContainer(node: unknown): void
/// ```
pub fn azure_container_images_add_container(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addContainer")
}

/// ```typescript
/// collectJobs(jobs: unknown): void
/// ```
pub fn azure_container_images_collect_jobs(_jobs_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectJobs")
}

/// ```typescript
/// alignPythonVersionLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_python_version_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignPythonVersionLine")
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
/// alignRuntimeTxtLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_runtime_txt_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignRuntimeTxtLine")
}

/// ```typescript
/// alignPipfileLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_pipfile_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignPipfileLine")
}

/// ```typescript
/// alignDockerfileFromLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_dockerfile_from_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignDockerfileFromLine")
}

/// ```typescript
/// alignSetupPythonLine(_pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_setup_python_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupPythonLine")
}

/// ```typescript
/// collectAlignable(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn collect_alignable(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "collectAlignable")
}

/// ```typescript
/// matches(_path, name)
/// ```
pub fn matches(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(_path, name)
/// ```
pub fn matches_2(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(_path, name)
/// ```
pub fn matches_3(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(path, name)
/// ```
pub fn matches_4(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(_path, name)
/// ```
pub fn matches_5(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(_path, name)
/// ```
pub fn matches_6(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// matches(path)
/// ```
pub fn matches_7(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// fileCollector(path: string, name: string): FileCollector | undefined
/// ```
pub fn file_collector(
    _path_1: &str,
    _name_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileCollector")
}

/// ```typescript
/// callback_609_31(candidate)
/// ```
pub fn file_collector_callback_609_31(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_609_31")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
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

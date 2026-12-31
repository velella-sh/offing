//! Scaffold for `src/drift/java.ts`.

const SOURCE: &str = "src/drift/java.ts";

/// ```typescript
/// candidateFiles(root: string): Promise<CandidateFile[]>
/// ```
pub fn candidate_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidateFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn candidate_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_76_38(left, right)
/// ```
pub fn candidate_files_walk_callback_76_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_38")
}

/// ```typescript
/// isCandidateName(path: string): boolean
/// ```
pub fn is_candidate_name(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCandidateName")
}

/// ```typescript
/// pin(path: string, line: number, source: string, raw: string, release: string | undefined, unresolved?: string, kind: "pin" | "floor" = "pin"): RuntimePin
/// ```
pub fn pin(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _raw_4: &str,
    _release_5: Option<&str>,
    _unresolved_6: Option<&str>,
    _kind_7: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pin")
}

/// ```typescript
/// unresolvedReason(value: string): string
/// ```
pub fn unresolved_reason(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unresolvedReason")
}

/// ```typescript
/// declarationReason(source: string, value: string): string
/// ```
pub fn declaration_reason(_source_1: &str, _value_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "declarationReason")
}

/// ```typescript
/// addJdkDeclaration(pins: RuntimePin[], path: string, source: string, declaration: JdkDeclaration | DynamicJdkDeclaration): void
/// ```
pub fn add_jdk_declaration(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _source_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addJdkDeclaration")
}

/// ```typescript
/// addJavaImage(pins: RuntimePin[], path: string, source: string, value: string, line: number): void
/// ```
pub fn add_java_image(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _source_3: &str,
    _value_4: &str,
    _line_5: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addJavaImage")
}

/// ```typescript
/// leadingJdkMajor(value: string): number | undefined
/// ```
pub fn leading_jdk_major(_value_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "leadingJdkMajor")
}

/// ```typescript
/// imageFamily(value: string): { kind: "direct" | "build"; tag?: string } | undefined
/// ```
pub fn image_family(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "imageFamily")
}

/// ```typescript
/// javaImagePin(path: string, source: string, value: string, line: number): RuntimePin | undefined
/// ```
pub fn java_image_pin(
    _path_1: &str,
    _source_2: &str,
    _value_3: &str,
    _line_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "javaImagePin")
}

/// ```typescript
/// setupJavaValue(node: unknown): string | undefined
/// ```
pub fn setup_java_value(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "setupJavaValue")
}

/// ```typescript
/// javaNodeLine(counter: LineCounter, node: unknown): number
/// ```
pub fn java_node_line(
    _counter_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "javaNodeLine")
}

/// ```typescript
/// addSetupJavaVersion(versions: SetupJavaVersion[], node: unknown, counter: LineCounter, direct: boolean, group?: string): void
/// ```
pub fn add_setup_java_version(
    _versions_1: &[serde_json::Value],
    _node_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
    _direct_4: bool,
    _group_5: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addSetupJavaVersion")
}

/// ```typescript
/// appendJavaVersionsOfStep(versions: SetupJavaVersion[], step: YAMLMap, matrix: unknown, counter: LineCounter): void
/// ```
pub fn append_java_versions_of_step(
    _versions_1: &[serde_json::Value],
    _step_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _counter_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendJavaVersionsOfStep")
}

/// ```typescript
/// appendJavaVersionsOfJob(versions: SetupJavaVersion[], job: YAMLMap, counter: LineCounter): void
/// ```
pub fn append_java_versions_of_job(
    _versions_1: &[serde_json::Value],
    _job_2: &serde_json::Value,
    _counter_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendJavaVersionsOfJob")
}

/// ```typescript
/// setupJavaVersions(contents: string): SetupJavaVersion[]
/// ```
pub fn setup_java_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupJavaVersions")
}

/// ```typescript
/// isLiteralJdkValue(value: string): boolean
/// ```
pub fn is_literal_jdk_value(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLiteralJdkValue")
}

/// ```typescript
/// buildJdkReplacement(text: string, release: string): string | undefined
/// ```
pub fn build_jdk_replacement(_text_1: &str, _release_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "buildJdkReplacement")
}

/// ```typescript
/// alignImageLine(lineText: string, raw: string, release: string): string | undefined
/// ```
pub fn align_image_line(
    _line_text_1: &str,
    _raw_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignImageLine")
}

/// ```typescript
/// pomPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn pom_pins(_path_1: &str, _contents_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pomPins")
}

/// ```typescript
/// gradlePins(path: string, name: string, contents: string): RuntimePin[]
/// ```
pub fn gradle_pins(
    _path_1: &str,
    _name_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "gradlePins")
}

/// ```typescript
/// declaredPins(path: string, source: string, declarations: readonly (JdkDeclaration | DynamicJdkDeclaration)[]): RuntimePin[]
/// ```
pub fn declared_pins(
    _path_1: &str,
    _source_2: &str,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declaredPins")
}

/// ```typescript
/// dockerfilePins(path: string, name: string, contents: string): RuntimePin[]
/// ```
pub fn dockerfile_pins(
    _path_1: &str,
    _name_2: &str,
    _contents_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dockerfilePins")
}

/// ```typescript
/// addRunPin(pins: RuntimePin[], path: string, name: string, declaration: DockerfileRuntimeDeclaration): void
/// ```
pub fn add_run_pin(
    _pins_1: &[serde_json::Value],
    _path_2: &str,
    _name_3: &str,
    _declaration_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addRunPin")
}

/// ```typescript
/// imagePins(path: string, items: readonly { line: number; value: string }[]): RuntimePin[]
/// ```
pub fn image_pins(
    _path_1: &str,
    _items_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "imagePins")
}

/// ```typescript
/// setupJavaPin(path: string, version: SetupJavaVersion): RuntimePin
/// ```
pub fn setup_java_pin(
    _path_1: &str,
    _version_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setupJavaPin")
}

/// ```typescript
/// setupJavaPins(path: string, contents: string): RuntimePin[]
/// ```
pub fn setup_java_pins(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupJavaPins")
}

/// ```typescript
/// callback_419_42(version)
/// ```
pub fn setup_java_pins_callback_419_42(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_419_42")
}

/// ```typescript
/// candidateKind(name: string, path: string): CandidateFileKind | undefined
/// ```
pub fn candidate_kind(
    _name_1: &str,
    _path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "candidateKind")
}

/// ```typescript
/// pom(path, _name, contents)
/// ```
pub fn pom(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pom")
}

/// ```typescript
/// gradle(path, name, contents)
/// ```
pub fn gradle(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gradle")
}

/// ```typescript
/// "java-version"(path, _name, contents)
/// ```
pub fn java_version(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"java-version\"")
}

/// ```typescript
/// sdkmanrc(path, _name, contents)
/// ```
pub fn sdkmanrc(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sdkmanrc")
}

/// ```typescript
/// "tool-versions"(path, _name, contents)
/// ```
pub fn tool_versions(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"tool-versions\"")
}

/// ```typescript
/// gitlab(path, _name, contents)
/// ```
pub fn gitlab(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlab")
}

/// ```typescript
/// circleci(path, _name, contents)
/// ```
pub fn circleci(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "circleci")
}

/// ```typescript
/// workflow(path, _name, contents)
/// ```
pub fn workflow(
    _path_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _contents_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflow")
}

/// ```typescript
/// candidateText(file: CandidateFile): Promise<string | undefined>
/// ```
pub fn candidate_text(_file_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "candidateText")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// alignJavaVersionFile(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_java_version_file(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignJavaVersionFile")
}

/// ```typescript
/// alignSdkmanrcLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_sdkmanrc_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSdkmanrcLine")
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
/// alignSetupJavaLine(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_setup_java_line(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignSetupJavaLine")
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
/// rewrite(pin, lineText, release)
/// ```
pub fn rewrite(
    _pin_1: &serde_json::Value,
    _line_text_2: &serde_json::Value,
    _release_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// align(candidate: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align(
    _candidate_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "align")
}

/// ```typescript
/// callback_529_38(entry)
/// ```
pub fn align_callback_529_38(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_529_38")
}

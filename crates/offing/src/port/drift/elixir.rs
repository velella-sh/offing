//! Scaffold for `src/drift/elixir.ts`.

const SOURCE: &str = "src/drift/elixir.ts";

/// ```typescript
/// fileKind(name: string, directory: string): ElixirFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// elixirFiles(root: string): Promise<ElixirFile[]>
/// ```
pub fn elixir_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "elixirFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn elixir_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_125_38(left, right)
/// ```
pub fn elixir_files_walk_callback_125_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_38")
}

/// ```typescript
/// elixirReleaseOf(value: string): string | undefined
/// ```
pub fn elixir_release_of(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "elixirReleaseOf")
}

/// ```typescript
/// majorMinor(version: string): string | undefined
/// ```
pub fn major_minor(_version_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "majorMinor")
}

/// ```typescript
/// erlangReleaseOf(value: string): string | undefined
/// ```
pub fn erlang_release_of(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "erlangReleaseOf")
}

/// ```typescript
/// otpInputReleaseOf(value: string): string | undefined
/// ```
pub fn otp_input_release_of(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "otpInputReleaseOf")
}

/// ```typescript
/// floorRelease(value: string): string | undefined
/// ```
pub fn floor_release(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "floorRelease")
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
/// otpSuffix(value: string): string
/// ```
pub fn otp_suffix(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "otpSuffix")
}

/// ```typescript
/// collectElixirVersionFile(contents: string, path: string, pins: ElixirPins): void
/// ```
pub fn collect_elixir_version_file(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectElixirVersionFile")
}

/// ```typescript
/// pushOtpDerived(path: string, line: number, source: string, raw: string, otpMajor: string | undefined, pins: ElixirPins): void
/// ```
pub fn push_otp_derived(
    _path_1: &str,
    _line_2: f64,
    _source_3: &str,
    _raw_4: &str,
    _otp_major_5: Option<&str>,
    _pins_6: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pushOtpDerived")
}

/// ```typescript
/// collectToolVersions(contents: string, path: string, pins: ElixirPins): void
/// ```
pub fn collect_tool_versions(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectToolVersions")
}

/// ```typescript
/// collectMixExs(contents: string, path: string, pins: ElixirPins): void
/// ```
pub fn collect_mix_exs(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectMixExs")
}

/// ```typescript
/// isElixirImage(image: ImageReference): boolean
/// ```
pub fn is_elixir_image(_image_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isElixirImage")
}

/// ```typescript
/// capturedElixirRelease(version: string | undefined, tag: string): Resolved
/// ```
pub fn captured_elixir_release(
    _version_1: Option<&str>,
    _tag_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "capturedElixirRelease")
}

/// ```typescript
/// imagePins(value: string, line: number, source: string, path: string, pins: ElixirPins): void
/// ```
pub fn image_pins(
    _value_1: &str,
    _line_2: f64,
    _source_3: &str,
    _path_4: &str,
    _pins_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "imagePins")
}

/// ```typescript
/// collectDockerfile(contents: string, path: string, pins: ElixirPins): void
/// ```
pub fn collect_dockerfile(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDockerfile")
}

/// ```typescript
/// imagePinsAll(references: ReadonlyArray<{ value: string; line: number }>, source: string, path: string, pins: ElixirPins): void
/// ```
pub fn image_pins_all(
    _references_1: &[serde_json::Value],
    _source_2: &str,
    _path_3: &str,
    _pins_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "imagePinsAll")
}

/// ```typescript
/// textOf(node: Node): string | undefined
/// ```
pub fn text_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "textOf")
}

/// ```typescript
/// readSetupBeamInput(inputs: YAMLMap, name: SetupBeamInput["input"], matrix: unknown, lineOf: (node: Node) => number, found: SetupBeamInput[]): void
/// ```
pub fn read_setup_beam_input(
    _inputs_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _matrix_3: &serde_json::Value,
    _line_of_4: &serde_json::Value,
    _found_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readSetupBeamInput")
}

/// ```typescript
/// add(item: Node, isMatrix: boolean): void
/// ```
pub fn read_setup_beam_input_add(
    _item_1: &serde_json::Value,
    _is_matrix_2: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// setupBeamInputs(contents: string): SetupBeamInput[]
/// ```
pub fn setup_beam_inputs(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupBeamInputs")
}

/// ```typescript
/// lineOf(node: Node): number
/// ```
pub fn setup_beam_inputs_line_of(_node_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// elixirResolved(value: string): Resolved
/// ```
pub fn elixir_resolved(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "elixirResolved")
}

/// ```typescript
/// otpVersionResolved(value: string): Resolved
/// ```
pub fn otp_version_resolved(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "otpVersionResolved")
}

/// ```typescript
/// collectWorkflow(contents: string, path: string, pins: ElixirPins): void
/// ```
pub fn collect_workflow(
    _contents_1: &str,
    _path_2: &str,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectWorkflow")
}

/// ```typescript
/// collectAll(root: string): Promise<ElixirPins>
/// ```
pub fn collect_all(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectAll")
}

/// ```typescript
/// alignImageTag(pin: RuntimePin, lineText: string, newTag: string): string | undefined
/// ```
pub fn align_image_tag(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _new_tag_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignImageTag")
}

/// ```typescript
/// isImageSource(source: string): boolean
/// ```
pub fn is_image_source(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isImageSource")
}

/// ```typescript
/// elixirImageMatch(pin: RuntimePin): RegExpExecArray | null
/// ```
pub fn elixir_image_match(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "elixirImageMatch")
}

/// ```typescript
/// alignElixirImage(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_elixir_image(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignElixirImage")
}

/// ```typescript
/// alignErlangImage(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_erlang_image(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignErlangImage")
}

/// ```typescript
/// alignElixir(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_elixir(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignElixir")
}

/// ```typescript
/// alignOtpSuffix(pin: RuntimePin, lineText: string, release: string, pattern: RegExp): string | undefined
/// ```
pub fn align_otp_suffix(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
    _pattern_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignOtpSuffix")
}

/// ```typescript
/// alignErlang(pin: RuntimePin, lineText: string, release: string): string | undefined
/// ```
pub fn align_erlang(
    _pin_1: &serde_json::Value,
    _line_text_2: &str,
    _release_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "alignErlang")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// collect(root: string): Promise<RuntimePin[]>
/// ```
pub fn collect_2(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collect")
}

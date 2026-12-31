//! Scaffold for `src/detectors/container/parse-dockerfile.ts`.

const SOURCE: &str = "src/detectors/container/parse-dockerfile.ts";

/// ```typescript
/// heredocStarts(text: string): HereDocument[]
/// ```
pub fn heredoc_starts(_text_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "heredocStarts")
}

/// ```typescript
/// callback_78_45(match)
/// ```
pub fn heredoc_starts_callback_78_45(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_45")
}

/// ```typescript
/// logicalLines(contents: string): LogicalLine[]
/// ```
pub fn logical_lines(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "logicalLines")
}

/// ```typescript
/// literalVersion(token: string): string | undefined
/// ```
pub fn literal_version(_token_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "literalVersion")
}

/// ```typescript
/// lineAt(logical: LogicalLine, offset: number): number
/// ```
pub fn line_at(_logical_1: &serde_json::Value, _offset_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// runtimePins(logical: LogicalLine): DockerfileRuntimeDeclaration[]
/// ```
pub fn runtime_pins(_logical_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimePins")
}

/// ```typescript
/// legacyInstructions(logical: LogicalLine): Array<DockerfileMaintainerDeclaration | DockerfileLegacyEnvDeclaration>
/// ```
pub fn legacy_instructions(
    _logical_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "legacyInstructions")
}

/// ```typescript
/// expandArguments(value: string, defaults: ReadonlyMap<string, string>): string
/// ```
pub fn expand_arguments(
    _value_1: &str,
    _defaults_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "expandArguments")
}

/// ```typescript
/// callback_214_34(token: string, braced?: string, bare?: string)
/// ```
pub fn expand_arguments_callback_214_34(
    _token_1: &str,
    _braced_2: Option<&str>,
    _bare_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_214_34")
}

/// ```typescript
/// readArgument(text: string, defaults: Map<string, string>): void
/// ```
pub fn read_argument(_text_1: &str, _defaults_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readArgument")
}

/// ```typescript
/// startStage(logical: LogicalLine, defaults: ReadonlyMap<string, string>, names: ReadonlyMap<string, number>, index: number): DockerfileStage | undefined
/// ```
pub fn start_stage(
    _logical_1: &serde_json::Value,
    _defaults_2: &serde_json::Value,
    _names_3: &serde_json::Value,
    _index_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "startStage")
}

/// ```typescript
/// stageDetails(logical: LogicalLine, stage: DockerfileStage, names: ReadonlyMap<string, number>): void
/// ```
pub fn stage_details(
    _logical_1: &serde_json::Value,
    _stage_2: &serde_json::Value,
    _names_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stageDetails")
}

/// ```typescript
/// addStageDeclaration(stage: DockerfileStage, declarations: DockerfileDeclaration[]): void
/// ```
pub fn add_stage_declaration(
    _stage_1: &serde_json::Value,
    _declarations_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addStageDeclaration")
}

/// ```typescript
/// parseDockerfileBuild(contents: string, resolveDefaults = true): {
///   declarations: DockerfileDeclaration[];
///   stages: DockerfileStage[];
/// }
/// ```
pub fn parse_dockerfile_build(
    _contents_1: &str,
    _resolve_defaults_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseDockerfileBuild")
}

/// ```typescript
/// parseDockerfile(contents: string): DockerfileDeclaration[]
/// ```
pub fn parse_dockerfile(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseDockerfile")
}

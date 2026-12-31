//! Scaffold for `src/github-action/inputs.ts`.

const SOURCE: &str = "src/github-action/inputs.ts";

/// ```typescript
/// callback_12_56(severity, index)
/// ```
pub fn callback_12_56(
    _severity_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_56")
}

/// ```typescript
/// parseGate(value: SeverityGate | undefined, configured?: SeverityGate): SeverityGate
/// ```
pub fn parse_gate(
    _value_1: Option<&serde_json::Value>,
    _configured_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGate")
}

/// ```typescript
/// parsePathsInput(value: string): string[]
/// ```
pub fn parse_paths_input(_value_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "parsePathsInput")
}

/// ```typescript
/// callback_26_10(line)
/// ```
pub fn parse_paths_input_callback_26_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_10")
}

/// ```typescript
/// callback_27_13(line)
/// ```
pub fn parse_paths_input_callback_27_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_13")
}

/// ```typescript
/// parseLifecycleGateInputs(endedInput?: string, daysInput?: string)
/// ```
pub fn parse_lifecycle_gate_inputs(
    _ended_input_1: Option<&str>,
    _days_input_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseLifecycleGateInputs")
}

/// ```typescript
/// parseSbomInput(value: string | undefined, mode: "scan" | "diff", paths: readonly string[]): string | undefined
/// ```
pub fn parse_sbom_input(
    _value_1: Option<&str>,
    _mode_2: &str,
    _paths_3: &[String],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "parseSbomInput")
}

/// ```typescript
/// parseImageInput(value: string | undefined): ImageInput | undefined
/// ```
pub fn parse_image_input(_value_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseImageInput")
}

/// ```typescript
/// validateImageScanMode(options: Pick<GitHubActionOptions, "image" | "sbom" | "mode" | "paths"> & {
///     releaseGateDays?: number | string;
///   }): void
/// ```
pub fn validate_image_scan_mode(_options_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateImageScanMode")
}

/// ```typescript
/// actionArtifacts(env: Record<string, string | undefined>, mode: "scan" | "diff", paths: string[])
/// ```
pub fn action_artifacts(
    _env_1: &serde_json::Value,
    _mode_2: &str,
    _paths_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionArtifacts")
}

/// ```typescript
/// isGlobPattern(pattern: string): boolean
/// ```
pub fn is_glob_pattern(_pattern_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isGlobPattern")
}

/// ```typescript
/// expandDirectoryGlob(base: string, pattern: string): Promise<string[]>
/// ```
pub fn expand_directory_glob(_base_1: &str, _pattern_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "expandDirectoryGlob")
}

/// ```typescript
/// walk(directory: string, relative: string, depth: number): Promise<void>
/// ```
pub fn expand_directory_glob_walk(
    _directory_1: &str,
    _relative_2: &str,
    _depth_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_110_18(left, right)
/// ```
pub fn expand_directory_glob_walk_callback_110_18(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_18")
}

/// ```typescript
/// resolveScanPaths(base: string, patterns: readonly string[]): Promise<string[]>
/// ```
pub fn resolve_scan_paths(_base_1: &str, _patterns_2: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "resolveScanPaths")
}

/// ```typescript
/// callback_165_29(left, right)
/// ```
pub fn resolve_scan_paths_callback_165_29(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_29")
}

/// ```typescript
/// parseAnnotations(value: AnnotationScope | undefined, mode: "scan" | "diff"): AnnotationScope
/// ```
pub fn parse_annotations(
    _value_1: Option<&serde_json::Value>,
    _mode_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAnnotations")
}

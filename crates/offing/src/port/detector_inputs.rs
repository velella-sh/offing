//! Scaffold for `src/detector-inputs.ts`.

const SOURCE: &str = "src/detector-inputs.ts";

/// ```typescript
/// wildcard(pattern: string): RegExp
/// ```
pub fn wildcard(_pattern_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "wildcard")
}

/// ```typescript
/// trimTrailingSlashes(value: string): string
/// ```
pub fn trim_trailing_slashes(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "trimTrailingSlashes")
}

/// ```typescript
/// compileInputs(inputs: DetectorInputs): CompiledInputs
/// ```
pub fn compile_inputs(
    _inputs_1: &crate::types::DetectorInputs,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compileInputs")
}

/// ```typescript
/// callback_38_88(extension)
/// ```
pub fn compile_inputs_callback_38_88(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_88")
}

/// ```typescript
/// directoryPrefixes(inputs: DetectorInputs, compiled: CompiledInputs): readonly string[]
/// ```
pub fn directory_prefixes(
    _inputs_1: &crate::types::DetectorInputs,
    _compiled_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "directoryPrefixes")
}

/// ```typescript
/// callback_48_51(directory)
/// ```
pub fn directory_prefixes_callback_48_51(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_51")
}

/// ```typescript
/// declaresInput(inputs: DetectorInputs, path: string): boolean
/// ```
pub fn declares_input(
    _inputs_1: &crate::types::DetectorInputs,
    _path_2: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "declaresInput")
}

/// ```typescript
/// callback_63_34(pattern)
/// ```
pub fn declares_input_callback_63_34(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_34")
}

/// ```typescript
/// callback_64_32(extension)
/// ```
pub fn declares_input_callback_64_32(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_32")
}

/// ```typescript
/// callback_66_5(prefix)
/// ```
pub fn declares_input_callback_66_5(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_5")
}

/// ```typescript
/// gitCasePattern(text: string): string
/// ```
pub fn git_case_pattern(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "gitCasePattern")
}

/// ```typescript
/// callback_71_36(letter)
/// ```
pub fn git_case_pattern_callback_71_36(
    _letter_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_36")
}

/// ```typescript
/// detectorSparsePatterns(declarations: readonly DetectorInputs[]): string[]
/// ```
pub fn detector_sparse_patterns(
    _declarations_1: &[crate::types::DetectorInputs],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "detectorSparsePatterns")
}

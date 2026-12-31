//! Scaffold for `src/prompt-segment.ts`.

const SOURCE: &str = "src/prompt-segment.ts";

/// ```typescript
/// parsePromptArguments(args: readonly string[]): PromptArguments | string
/// ```
pub fn parse_prompt_arguments(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePromptArguments")
}

/// ```typescript
/// readJson(file: string): unknown
/// ```
pub fn read_json(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJson")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// toManifest(value: unknown): CachedManifest
/// ```
pub fn to_manifest(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toManifest")
}

/// ```typescript
/// callback_86_43(file)
/// ```
pub fn to_manifest_callback_86_43(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_43")
}

/// ```typescript
/// callback_89_16(f)
/// ```
pub fn to_manifest_callback_89_16(
    _f_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_16")
}

/// ```typescript
/// gitRoot(start: string): string | undefined
/// ```
pub fn git_root(_start_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "gitRoot")
}

/// ```typescript
/// changedSince(root: string, manifests: readonly CachedManifest[], scannedAtMs: number): boolean
/// ```
pub fn changed_since(
    _root_1: &str,
    _manifests_2: &[serde_json::Value],
    _scanned_at_ms_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "changedSince")
}

/// ```typescript
/// summaryForRoot(root: string, directory: string, now: Date): PromptSummary | undefined
/// ```
pub fn summary_for_root(
    _root_1: &str,
    _directory_2: &str,
    _now_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "summaryForRoot")
}

/// ```typescript
/// callback_129_13(name)
/// ```
pub fn summary_for_root_callback_129_13(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_13")
}

/// ```typescript
/// callback_130_10(name)
/// ```
pub fn summary_for_root_callback_130_10(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_10")
}

/// ```typescript
/// callback_137_50(severity)
/// ```
pub fn summary_for_root_callback_137_50(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_50")
}

/// ```typescript
/// readPromptSummary(options: PromptOptions): PromptSummary | undefined
/// ```
pub fn read_prompt_summary(
    _options_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPromptSummary")
}

/// ```typescript
/// renderPromptSegment(options: PromptOptions): string
/// ```
pub fn render_prompt_segment(_options_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderPromptSegment")
}

/// ```typescript
/// runPrompt(parsed: PromptArguments): number
/// ```
pub fn run_prompt(_parsed_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runPrompt")
}

//! Scaffold for `src/commands/check-snippet.ts`.

const SOURCE: &str = "src/commands/check-snippet.ts";

/// ```typescript
/// snippetArguments(args: readonly string[], ctx: CommandContext): { path: string; projectFile?: string } | number
/// ```
pub fn snippet_arguments(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "snippetArguments")
}

/// ```typescript
/// loadProjectFile(path: string)
/// ```
pub fn load_project_file(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadProjectFile")
}

/// ```typescript
/// callback_54_72()
/// ```
pub fn load_project_file_callback_54_72() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_72")
}

/// ```typescript
/// readStream(stream: NodeJS.ReadableStream): Promise<string>
/// ```
pub fn read_stream(_stream_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readStream")
}

/// ```typescript
/// callback_64_30(resolveSnippet, rejectSnippet)
/// ```
pub fn read_stream_callback_64_30(
    _resolve_snippet_1: &serde_json::Value,
    _reject_snippet_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_30")
}

/// ```typescript
/// callback_66_23(chunk: Buffer)
/// ```
pub fn read_stream_callback_64_30_callback_66_23(
    _chunk_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_23")
}

/// ```typescript
/// callback_67_22()
/// ```
pub fn read_stream_callback_64_30_callback_67_22() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_22")
}

/// ```typescript
/// readMarkdownStdin(): Promise<string>
/// ```
pub fn read_markdown_stdin() -> crate::StubResult<String> {
    crate::stub(SOURCE, "readMarkdownStdin")
}

/// ```typescript
/// markdownInput(input: string): Promise<string>
/// ```
pub fn markdown_input(_input_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "markdownInput")
}

/// ```typescript
/// runMarkdown(args: readonly string[], ctx: CommandContext, json: boolean): Promise<number>
/// ```
pub fn run_markdown(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
    _json_3: bool,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runMarkdown")
}

/// ```typescript
/// callback_97_41(arg)
/// ```
pub fn run_markdown_callback_97_41(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_41")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_123_51(state)
/// ```
pub fn run_callback_123_51(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_51")
}

/// ```typescript
/// callback_140_37({ replacement, ...finding })
/// ```
pub fn run_callback_123_51_callback_140_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_37")
}

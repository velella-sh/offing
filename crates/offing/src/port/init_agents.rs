//! Scaffold for `src/init-agents.ts`.

const SOURCE: &str = "src/init-agents.ts";

/// ```typescript
/// read(path: string): Promise<string | undefined>
/// ```
pub fn read(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// assertInside(root: string, path: string): Promise<void>
/// ```
pub fn assert_inside(_root_1: &str, _path_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertInside")
}

/// ```typescript
/// updateAgentFile(root: string, file: string, options: AgentFileOptions = {}): Promise<InitAgentsResult>
/// ```
pub fn update_agent_file(
    _root_1: &str,
    _file_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updateAgentFile")
}

/// ```typescript
/// hookFileResult(options: InitClaudeHooksOptions, file: string, update: (before: string | undefined) => string | undefined, mode?: number): Promise<InitClaudeHooksResult>
/// ```
pub fn hook_file_result(
    _options_1: &serde_json::Value,
    _file_2: &str,
    _update_3: &serde_json::Value,
    _mode_4: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "hookFileResult")
}

/// ```typescript
/// callback_120_40()
/// ```
pub fn hook_file_result_callback_120_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_40")
}

/// ```typescript
/// parseHooksJson(text: string, file: string): unknown
/// ```
pub fn parse_hooks_json(_text_1: &str, _file_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseHooksJson")
}

/// ```typescript
/// initJsonHook(options: InitClaudeHooksOptions, file: string, spec: HookJson, merge: HookMerge, additionalHooks: readonly HookJson[] = []): Promise<InitClaudeHooksResult>
/// ```
pub fn init_json_hook(
    _options_1: &serde_json::Value,
    _file_2: &str,
    _spec_3: &serde_json::Value,
    _merge_4: &serde_json::Value,
    _additional_hooks_5: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initJsonHook")
}

/// ```typescript
/// callback_151_40(before)
/// ```
pub fn init_json_hook_callback_151_40(
    _before_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_40")
}

/// ```typescript
/// callback_166_44(content, hook)
/// ```
pub fn init_json_hook_callback_151_40_callback_166_44(
    _content_1: &serde_json::Value,
    _hook_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_44")
}

/// ```typescript
/// withManagedHook(text: string, file: string, spec: HookJson): string
/// ```
pub fn with_managed_hook(
    _text_1: &str,
    _file_2: &str,
    _spec_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withManagedHook")
}

/// ```typescript
/// callback_178_21(entry)
/// ```
pub fn with_managed_hook_callback_178_21(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_21")
}

/// ```typescript
/// sessionSpec(host: string, phase: "start" | "end"): HookJson
/// ```
pub fn session_spec(_host_1: &str, _phase_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sessionSpec")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// hasOffingPostToolUse(entries: readonly unknown[]): boolean
/// ```
pub fn has_offing_post_tool_use(_entries_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasOffingPostToolUse")
}

/// ```typescript
/// callback_215_23(entry)
/// ```
pub fn has_offing_post_tool_use_callback_215_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_215_23")
}

/// ```typescript
/// callback_218_7(hook)
/// ```
pub fn has_offing_post_tool_use_callback_215_23_callback_218_7(
    _hook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_7")
}

/// ```typescript
/// withClaudeCodePostToolUse(settings: unknown): {
///   settings: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_claude_code_post_tool_use(
    _settings_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withClaudeCodePostToolUse")
}

/// ```typescript
/// initClaudeHooks(options: InitClaudeHooksOptions): Promise<InitClaudeHooksResult>
/// ```
pub fn init_claude_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initClaudeHooks")
}

/// ```typescript
/// hasOffingCodexPostToolUse(entries: readonly unknown[]): boolean
/// ```
pub fn has_offing_codex_post_tool_use(_entries_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasOffingCodexPostToolUse")
}

/// ```typescript
/// callback_283_23(entry)
/// ```
pub fn has_offing_codex_post_tool_use_callback_283_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_283_23")
}

/// ```typescript
/// callback_286_7(hook)
/// ```
pub fn has_offing_codex_post_tool_use_callback_283_23_callback_286_7(
    _hook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_286_7")
}

/// ```typescript
/// withCodexPostToolUse(hooks: unknown): {
///   hooks: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_codex_post_tool_use(
    _hooks_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withCodexPostToolUse")
}

/// ```typescript
/// initCodexHooks(options: InitCodexHooksOptions): Promise<InitCodexHooksResult>
/// ```
pub fn init_codex_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initCodexHooks")
}

/// ```typescript
/// hasOffingAfterFileEdit(entries: readonly unknown[]): boolean
/// ```
pub fn has_offing_after_file_edit(_entries_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasOffingAfterFileEdit")
}

/// ```typescript
/// callback_357_5(entry)
/// ```
pub fn has_offing_after_file_edit_callback_357_5(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_357_5")
}

/// ```typescript
/// withCursorAfterFileEdit(document: unknown): {
///   document: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_cursor_after_file_edit(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withCursorAfterFileEdit")
}

/// ```typescript
/// callback_389_83(entry: unknown)
/// ```
pub fn with_cursor_after_file_edit_callback_389_83(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_389_83")
}

/// ```typescript
/// initCursorHooks(options: InitCursorHooksOptions): Promise<InitCursorHooksResult>
/// ```
pub fn init_cursor_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initCursorHooks")
}

/// ```typescript
/// hasOffingGeminiAfterTool(entries: readonly unknown[]): boolean
/// ```
pub fn has_offing_gemini_after_tool(_entries_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasOffingGeminiAfterTool")
}

/// ```typescript
/// callback_436_23(entry)
/// ```
pub fn has_offing_gemini_after_tool_callback_436_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_436_23")
}

/// ```typescript
/// callback_439_7(hook)
/// ```
pub fn has_offing_gemini_after_tool_callback_436_23_callback_439_7(
    _hook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_439_7")
}

/// ```typescript
/// withGeminiAfterTool(settings: unknown): {
///   settings: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_gemini_after_tool(
    _settings_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withGeminiAfterTool")
}

/// ```typescript
/// initGeminiHooks(options: InitGeminiHooksOptions): Promise<InitGeminiHooksResult>
/// ```
pub fn init_gemini_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initGeminiHooks")
}

/// ```typescript
/// isOffingCopilotEntry(entry: unknown): boolean
/// ```
pub fn is_offing_copilot_entry(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isOffingCopilotEntry")
}

/// ```typescript
/// callback_516_5(command)
/// ```
pub fn is_offing_copilot_entry_callback_516_5(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_516_5")
}

/// ```typescript
/// withCopilotPostToolUse(document: unknown): {
///   document: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_copilot_post_tool_use(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withCopilotPostToolUse")
}

/// ```typescript
/// initCopilotHooks(options: InitCopilotHooksOptions): Promise<InitCopilotHooksResult>
/// ```
pub fn init_copilot_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initCopilotHooks")
}

/// ```typescript
/// initClineHooks(options: InitClineHooksOptions): Promise<InitClineHooksResult>
/// ```
pub fn init_cline_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initClineHooks")
}

/// ```typescript
/// callback_602_5(before)
/// ```
pub fn init_cline_hooks_callback_602_5(
    _before_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_602_5")
}

/// ```typescript
/// initClineSessionStart(options: InitClineHooksOptions): Promise<InitClineHooksResult>
/// ```
pub fn init_cline_session_start(
    _options_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initClineSessionStart")
}

/// ```typescript
/// callback_622_5(before)
/// ```
pub fn init_cline_session_start_callback_622_5(
    _before_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_622_5")
}

/// ```typescript
/// hasOffingDevinPostToolUse(entries: readonly unknown[]): boolean
/// ```
pub fn has_offing_devin_post_tool_use(_entries_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasOffingDevinPostToolUse")
}

/// ```typescript
/// callback_644_23(entry)
/// ```
pub fn has_offing_devin_post_tool_use_callback_644_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_644_23")
}

/// ```typescript
/// callback_647_7(hook)
/// ```
pub fn has_offing_devin_post_tool_use_callback_644_23_callback_647_7(
    _hook_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_647_7")
}

/// ```typescript
/// withDevinPostToolUse(document: unknown): {
///   document: Record<string, unknown>;
///   change: "added" | "unchanged";
/// }
/// ```
pub fn with_devin_post_tool_use(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withDevinPostToolUse")
}

/// ```typescript
/// initDevinHooks(options: InitDevinHooksOptions): Promise<InitDevinHooksResult>
/// ```
pub fn init_devin_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initDevinHooks")
}

/// ```typescript
/// agentFileName(root: string, asked?: AgentFileName): Promise<AgentFileName>
/// ```
pub fn agent_file_name(
    _root_1: &str,
    _asked_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "agentFileName")
}

/// ```typescript
/// initAgents(options: InitAgentsOptions): Promise<InitAgentsResult>
/// ```
pub fn init_agents(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initAgents")
}

/// ```typescript
/// callback_707_40()
/// ```
pub fn init_agents_callback_707_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_707_40")
}

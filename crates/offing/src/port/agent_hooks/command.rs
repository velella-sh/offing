//! Scaffold for `src/agent-hooks/command.ts`.

const SOURCE: &str = "src/agent-hooks/command.ts";

/// ```typescript
/// parseHookArguments(argv: readonly string[]): HookArguments | undefined
/// ```
pub fn parse_hook_arguments(_argv_1: &[String]) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseHookArguments")
}

/// ```typescript
/// findingsAtGate(findings: readonly Finding[], gate: HookGate, edit: Parameters<typeof findingsForEdit>[1]): Finding[]
/// ```
pub fn findings_at_gate(
    _findings_1: &[crate::types::Finding],
    _gate_2: &serde_json::Value,
    _edit_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "findingsAtGate")
}

/// ```typescript
/// callback_67_49(finding)
/// ```
pub fn findings_at_gate_callback_67_49(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_49")
}

/// ```typescript
/// withTimeout<T>(operation: Promise<T>, timeoutMs: number): Promise<T | undefined>
/// ```
pub fn with_timeout(
    _operation_1: &serde_json::Value,
    _timeout_ms_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "withTimeout")
}

/// ```typescript
/// callback_72_41(resolvePromise)
/// ```
pub fn with_timeout_callback_72_41(
    _resolve_promise_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_41")
}

/// ```typescript
/// callback_73_24()
/// ```
pub fn with_timeout_callback_72_41_callback_73_24() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_24")
}

/// ```typescript
/// callback_75_52()
/// ```
pub fn with_timeout_callback_75_52() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_52")
}

/// ```typescript
/// isPreWrite(host: string, payload: unknown): boolean
/// ```
pub fn is_pre_write(_host_1: &str, _payload_2: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPreWrite")
}

/// ```typescript
/// missingDataResponse(host: string): HookResponse
/// ```
pub fn missing_data_response(_host_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "missingDataResponse")
}

/// ```typescript
/// remember(payload: unknown, observed: HookObservation, env: NodeJS.ProcessEnv): Promise<void>
/// ```
pub fn remember(
    _payload_1: &serde_json::Value,
    _observed_2: &serde_json::Value,
    _env_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "remember")
}

/// ```typescript
/// respondTo(args: HookArguments, payload: unknown, adapter: HostAdapter, options: HookOptions, observe: Observe): Promise<HookResponse>
/// ```
pub fn respond_to(
    _args_1: &serde_json::Value,
    _payload_2: &serde_json::Value,
    _adapter_3: &serde_json::Value,
    _options_4: &serde_json::Value,
    _observe_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "respondTo")
}

/// ```typescript
/// callback_121_72(root, findings)
/// ```
pub fn respond_to_callback_121_72(
    _root_1: &serde_json::Value,
    _findings_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_72")
}

/// ```typescript
/// hookResponse(argv: readonly string[], stdin: string, options: HookOptions = {}): Promise<HookResponse>
/// ```
pub fn hook_response(
    _argv_1: &[String],
    _stdin_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "hookResponse")
}

/// ```typescript
/// callback_156_31(candidate)
/// ```
pub fn hook_response_callback_156_31(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_31")
}

/// ```typescript
/// callback_161_65(next)
/// ```
pub fn hook_response_callback_161_65(
    _next_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_65")
}

/// ```typescript
/// readStdin(): Promise<string>
/// ```
pub fn read_stdin() -> crate::StubResult<String> {
    crate::stub(SOURCE, "readStdin")
}

/// ```typescript
/// endSession(stdin: string, env: NodeJS.ProcessEnv): Promise<number>
/// ```
pub fn end_session(_stdin_1: &str, _env_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "endSession")
}

/// ```typescript
/// runHook(argv: readonly string[], options: HookOptions & { readonly stdin?: () => Promise<string> } = {}): Promise<number>
/// ```
pub fn run_hook(
    _argv_1: &[String],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runHook")
}

/// ```typescript
/// callback_209_42()
/// ```
pub fn run_hook_callback_209_42() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_42")
}

/// ```typescript
/// callback_211_64()
/// ```
pub fn run_hook_callback_211_64() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_211_64")
}

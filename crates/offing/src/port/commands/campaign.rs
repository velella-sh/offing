//! Scaffold for `src/commands/campaign.ts`.

const SOURCE: &str = "src/commands/campaign.ts";

/// ```typescript
/// render(state: CampaignState): string
/// ```
pub fn render(_state_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "render")
}

/// ```typescript
/// parse(args: string[])
/// ```
pub fn parse(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// write(state: CampaignState, json?: boolean, message?: string): number
/// ```
pub fn write(
    _state_1: &serde_json::Value,
    _json_2: Option<bool>,
    _message_3: Option<&str>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// notUsed(values: ReturnType<typeof parse>["values"]): boolean
/// ```
pub fn not_used(_values_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "notUsed")
}

/// ```typescript
/// badUsage(ctx: CommandContext)
/// ```
pub fn bad_usage(_ctx_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badUsage")
}

/// ```typescript
/// track(execution: Execution, file: string, approval: string, json?: boolean)
/// ```
pub fn track(
    _execution_1: &serde_json::Value,
    _file_2: &str,
    _approval_3: &str,
    _json_4: Option<bool>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "track")
}

/// ```typescript
/// callback_95_41(state)
/// ```
pub fn track_callback_95_41(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_41")
}

/// ```typescript
/// hostCommand(execution: Execution, action: string | undefined, file: string, values: Values, ctx: CommandContext)
/// ```
pub fn host_command(
    _execution_1: &serde_json::Value,
    _action_2: Option<&str>,
    _file_3: &str,
    _values_4: &serde_json::Value,
    _ctx_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "hostCommand")
}

/// ```typescript
/// callback_125_41(state, save)
/// ```
pub fn host_command_callback_125_41(
    _state_1: &serde_json::Value,
    _save_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_41")
}

/// ```typescript
/// localCommand(execution: Execution, action: string | undefined, file: string, repository: string | undefined, values: Values, ctx: CommandContext)
/// ```
pub fn local_command(
    _execution_1: &serde_json::Value,
    _action_2: Option<&str>,
    _file_3: &str,
    _repository_4: Option<&str>,
    _values_5: &serde_json::Value,
    _ctx_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localCommand")
}

/// ```typescript
/// callback_141_43(state, save)
/// ```
pub fn local_command_callback_141_43(
    _state_1: &serde_json::Value,
    _save_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_43")
}

/// ```typescript
/// callback_155_41(state, save)
/// ```
pub fn local_command_callback_155_41(
    _state_1: &serde_json::Value,
    _save_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_41")
}

/// ```typescript
/// mutate(action: string | undefined, file: string, repository: string | undefined, values: Values, ctx: CommandContext): Promise<number>
/// ```
pub fn mutate(
    _action_1: Option<&str>,
    _file_2: &str,
    _repository_3: Option<&str>,
    _values_4: &serde_json::Value,
    _ctx_5: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "mutate")
}

/// ```typescript
/// run(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "run")
}

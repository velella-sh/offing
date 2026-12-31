//! Scaffold for `src/commands/policy.ts`.

const SOURCE: &str = "src/commands/policy.ts";

/// ```typescript
/// parseOptions(args: readonly string[])
/// ```
pub fn parse_options(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseOptions")
}

/// ```typescript
/// parseOperands(positionals: readonly string[])
/// ```
pub fn parse_operands(_positionals_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseOperands")
}

/// ```typescript
/// renderPolicy(effective: EffectivePolicy, rule: string | undefined): string | undefined
/// ```
pub fn render_policy(
    _effective_1: &serde_json::Value,
    _rule_2: Option<&str>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "renderPolicy")
}

/// ```typescript
/// callback_32_42(entry)
/// ```
pub fn render_policy_callback_32_42(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_42")
}

/// ```typescript
/// callback_34_35(key)
/// ```
pub fn render_policy_callback_34_35(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_35")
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

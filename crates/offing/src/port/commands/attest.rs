//! Scaffold for `src/commands/attest.ts`.

const SOURCE: &str = "src/commands/attest.ts";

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
/// create(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn create(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "create")
}

/// ```typescript
/// callback_38_52()
/// ```
pub fn create_callback_38_52() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_52")
}

/// ```typescript
/// check(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn check(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// callback_61_38({ purl, name, version, status, rules, location })
/// ```
pub fn check_callback_61_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_38")
}

/// ```typescript
/// callback_62_29({ ruleId, daysLeft })
/// ```
pub fn check_callback_61_38_callback_62_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_29")
}

//! Scaffold for `src/commands/setup.ts`.

const SOURCE: &str = "src/commands/setup.ts";

/// ```typescript
/// usage(): string
/// ```
pub fn usage() -> crate::StubResult<String> {
    crate::stub(SOURCE, "usage")
}

/// ```typescript
/// created(file)
/// ```
pub fn created(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "created")
}

/// ```typescript
/// added(file)
/// ```
pub fn added(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "added")
}

/// ```typescript
/// updated(file)
/// ```
pub fn updated(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updated")
}

/// ```typescript
/// unchanged(file)
/// ```
pub fn unchanged(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unchanged")
}

/// ```typescript
/// readChoice(args: readonly string[]): { root: string; dryRun: boolean; yes: boolean } | undefined
/// ```
pub fn read_choice(_args_1: &[String]) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readChoice")
}

/// ```typescript
/// callback_24_34(argument)
/// ```
pub fn read_choice_callback_24_34(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_34")
}

/// ```typescript
/// callback_25_17(argument)
/// ```
pub fn read_choice_callback_25_17(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_17")
}

/// ```typescript
/// printPlan(plan: SetupPlan): void
/// ```
pub fn print_plan(_plan_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printPlan")
}

/// ```typescript
/// confirmWrite(ctx: CommandContext): Promise<number | undefined>
/// ```
pub fn confirm_write(_ctx_1: &serde_json::Value) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "confirmWrite")
}

/// ```typescript
/// installSkills(plan: SetupPlan, root: string, yes: boolean, ctx: CommandContext): number
/// ```
pub fn install_skills(
    _plan_1: &serde_json::Value,
    _root_2: &str,
    _yes_3: bool,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "installSkills")
}

/// ```typescript
/// callback_84_71(item)
/// ```
pub fn install_skills_callback_84_71(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_71")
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
/// callback_116_48(entry)
/// ```
pub fn run_callback_116_48(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_48")
}

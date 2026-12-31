//! Scaffold for `src/commands/badge.ts`.

const SOURCE: &str = "src/commands/badge.ts";

/// ```typescript
/// argumentAt(args: readonly string[], index: number): string
/// ```
pub fn argument_at(_args_1: &[String], _index_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "argumentAt")
}

/// ```typescript
/// parseBadgeArgs(args: readonly string[], ctx: CommandContext): BadgeOptions | number
/// ```
pub fn parse_badge_args(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseBadgeArgs")
}

/// ```typescript
/// printBadgeEndpoint(path: string, ctx: CommandContext): Promise<number>
/// ```
pub fn print_badge_endpoint(_path_1: &str, _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "printBadgeEndpoint")
}

/// ```typescript
/// badgeOwner(options: BadgeOptions): string | undefined
/// ```
pub fn badge_owner(_options_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "badgeOwner")
}

/// ```typescript
/// printBadgeSnippet(options: BadgeOptions, ctx: CommandContext): number
/// ```
pub fn print_badge_snippet(
    _options_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "printBadgeSnippet")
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

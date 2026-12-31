//! Scaffold for `src/usage/ruby.ts`.

const SOURCE: &str = "src/usage/ruby.ts";

/// ```typescript
/// resolveRubyAlias(name: string, assigned: ReadonlyMap<string, string>, memo: Map<string, string | undefined>): string | undefined
/// ```
pub fn resolve_ruby_alias(
    _name_1: &str,
    _assigned_2: &serde_json::Value,
    _memo_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolveRubyAlias")
}

/// ```typescript
/// rubyAliases(maskedLines: readonly string[]): RubyAlias[]
/// ```
pub fn ruby_aliases(_masked_lines_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rubyAliases")
}

/// ```typescript
/// rubyReceivers(target: string, aliases: readonly RubyAlias[]): string[][]
/// ```
pub fn ruby_receivers(
    _target_1: &str,
    _aliases_2: &[serde_json::Value],
) -> crate::StubResult<Vec<Vec<String>>> {
    crate::stub(SOURCE, "rubyReceivers")
}

/// ```typescript
/// callback_69_46(part)
/// ```
pub fn ruby_receivers_callback_69_46(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_46")
}

/// ```typescript
/// callback_77_27(part, index)
/// ```
pub fn ruby_receivers_callback_77_27(
    _part_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_27")
}

/// ```typescript
/// rubyImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn ruby_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rubyImports")
}

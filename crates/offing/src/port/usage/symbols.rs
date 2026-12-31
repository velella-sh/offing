//! Scaffold for `src/usage/symbols.ts`.

const SOURCE: &str = "src/usage/symbols.ts";

/// ```typescript
/// withoutNodePrefix(module: string): string
/// ```
pub fn without_node_prefix(_module_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withoutNodePrefix")
}

/// ```typescript
/// sameModule(language: SymbolUsageMatcher["language"], bound: SymbolBinding, module: string): boolean
/// ```
pub fn same_module(
    _language_1: &serde_json::Value,
    _bound_2: &serde_json::Value,
    _module_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameModule")
}

/// ```typescript
/// resolve(matcher: SymbolUsageMatcher, occurrence: SymbolOccurrence, bindings: readonly SymbolBinding[]): string | undefined
/// ```
pub fn resolve(
    _matcher_1: &serde_json::Value,
    _occurrence_2: &serde_json::Value,
    _bindings_3: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolve")
}

/// ```typescript
/// callback_45_26(binding)
/// ```
pub fn resolve_callback_45_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_26")
}

/// ```typescript
/// callback_54_24(part, index)
/// ```
pub fn resolve_callback_54_24(
    _part_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_24")
}

/// ```typescript
/// symbolUsages(matchers: readonly SymbolUsageMatcher[], occurrences: readonly SymbolOccurrence[], bindings: readonly SymbolBinding[], describe: (node: Node) => Pick<SourceUsage, "location" | "excerpt">, file: { language: SourceUsage["language"] }): SourceUsage[]
/// ```
pub fn symbol_usages(
    _matchers_1: &[serde_json::Value],
    _occurrences_2: &[serde_json::Value],
    _bindings_3: &[serde_json::Value],
    _describe_4: &serde_json::Value,
    _file_5: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::SourceUsage>> {
    crate::stub(SOURCE, "symbolUsages")
}

/// ```typescript
/// reportedNode(matcher: SymbolUsageMatcher, occurrence: SymbolOccurrence, name: string): { node: Node; symbol: string } | undefined
/// ```
pub fn reported_node(
    _matcher_1: &serde_json::Value,
    _occurrence_2: &serde_json::Value,
    _name_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "reportedNode")
}

/// ```typescript
/// optionNode(matcher: SymbolUsageMatcher, occurrence: SymbolOccurrence, name: string): { node: Node; symbol: string } | undefined
/// ```
pub fn option_node(
    _matcher_1: &serde_json::Value,
    _occurrence_2: &serde_json::Value,
    _name_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "optionNode")
}

/// ```typescript
/// pythonOption(options: readonly Map<string, Node>[], name: string, position: number | undefined): Node | undefined
/// ```
pub fn python_option(
    _options_1: &[serde_json::Value],
    _name_2: &str,
    _position_3: Option<f64>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pythonOption")
}

/// ```typescript
/// symbolMatchersFor(contract: SourceUsageContract, language: SymbolUsageMatcher["language"]): SymbolUsageMatcher[]
/// ```
pub fn symbol_matchers_for(
    _contract_1: &crate::types::SourceUsageContract,
    _language_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "symbolMatchersFor")
}

/// ```typescript
/// callback_155_5(matcher): matcher is SymbolUsageMatcher
/// ```
pub fn symbol_matchers_for_callback_155_5(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_155_5")
}

/// ```typescript
/// wantsReferences(contracts: readonly SourceUsageContract[], language: SymbolUsageMatcher["language"]): boolean
/// ```
pub fn wants_references(
    _contracts_1: &[crate::types::SourceUsageContract],
    _language_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "wantsReferences")
}

/// ```typescript
/// callback_164_25(contract)
/// ```
pub fn wants_references_callback_164_25(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_25")
}

/// ```typescript
/// callback_165_48(matcher)
/// ```
pub fn wants_references_callback_164_25_callback_165_48(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_48")
}

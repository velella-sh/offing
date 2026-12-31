//! Scaffold for `src/usage/javascript.ts`.

const SOURCE: &str = "src/usage/javascript.ts";

/// ```typescript
/// chainOf(node: Node): Chain | undefined
/// ```
pub fn chain_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "chainOf")
}

/// ```typescript
/// patternEntries(pattern: Node): { key: string; local: string }[]
/// ```
pub fn pattern_entries(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "patternEntries")
}

/// ```typescript
/// symbolPath(binding: Binding, rest: readonly string[]): string
/// ```
pub fn symbol_path(
    _binding_1: &serde_json::Value,
    _rest_2: &[String],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "symbolPath")
}

/// ```typescript
/// objectOptions(argument: Node): Map<string, Node>
/// ```
pub fn object_options(_argument_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "objectOptions")
}

/// ```typescript
/// namesADeclaration(node: Node): boolean
/// ```
pub fn names_a_declaration(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "namesADeclaration")
}

/// ```typescript
/// boundPropertyName(captured: ReadonlyMap<string, Node>): string
/// ```
pub fn bound_property_name(_captured_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "boundPropertyName")
}

/// ```typescript
/// parameterBinds(parameter: Node | null, name: string): boolean
/// ```
pub fn parameter_binds(
    _parameter_1: Option<&serde_json::Value>,
    _name_2: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "parameterBinds")
}

/// ```typescript
/// shadowedByParameter(head: Node): boolean
/// ```
pub fn shadowed_by_parameter(_head_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "shadowedByParameter")
}

/// ```typescript
/// callback_157_40(parameter)
/// ```
pub fn shadowed_by_parameter_callback_157_40(
    _parameter_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_40")
}

/// ```typescript
/// javaScriptOccurrences(root: Node, callees: readonly Node[], wantsReferences: boolean): SymbolOccurrence[]
/// ```
pub fn java_script_occurrences(
    _root_1: &serde_json::Value,
    _callees_2: &[serde_json::Value],
    _wants_references_3: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "javaScriptOccurrences")
}

/// ```typescript
/// callback_184_50(argument)
/// ```
pub fn java_script_occurrences_callback_184_50(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_50")
}

/// ```typescript
/// isCalleeOrReceiver(node: Node): boolean
/// ```
pub fn is_callee_or_receiver(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCalleeOrReceiver")
}

/// ```typescript
/// rebindImportedAliases(budget: BindingBudget<Node>): void
/// ```
pub fn rebind_imported_aliases(_budget_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "rebindImportedAliases")
}

/// ```typescript
/// callback_217_45(candidate)
/// ```
pub fn rebind_imported_aliases_callback_217_45(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_217_45")
}

/// ```typescript
/// importBindings(captured: ReadonlyMap<string, Node>, module: string): Binding[]
/// ```
pub fn import_bindings(
    _captured_1: &serde_json::Value,
    _module_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "importBindings")
}

/// ```typescript
/// indexMatches(query: Query, root: Node, budget: BindingBudget<Node>): Map<number, ModuleReference>
/// ```
pub fn index_matches(
    _query_1: &serde_json::Value,
    _root_2: &serde_json::Value,
    _budget_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexMatches")
}

/// ```typescript
/// importUsages(module: string, scope: JavaScriptScope, usages: UsageList): void
/// ```
pub fn import_usages(
    _module_1: &str,
    _scope_2: &serde_json::Value,
    _usages_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "importUsages")
}

/// ```typescript
/// isCallTarget(target: string, binding: Binding, symbol: string, rest: readonly string[]): boolean
/// ```
pub fn is_call_target(
    _target_1: &str,
    _binding_2: &serde_json::Value,
    _symbol_3: &str,
    _rest_4: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCallTarget")
}

/// ```typescript
/// callUsages(matcher: CallUsageMatcher, scope: JavaScriptScope, usages: UsageList): void
/// ```
pub fn call_usages(
    _matcher_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _usages_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "callUsages")
}

/// ```typescript
/// callback_332_42(binding)
/// ```
pub fn call_usages_callback_332_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_332_42")
}

/// ```typescript
/// contractUsages(contract: SourceUsageContract, scope: JavaScriptScope): SourceUsage[]
/// ```
pub fn contract_usages(
    _contract_1: &crate::types::SourceUsageContract,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::SourceUsage>> {
    crate::stub(SOURCE, "contractUsages")
}

/// ```typescript
/// describe(node: Node): Pick<SourceUsage, "location" | "excerpt">
/// ```
pub fn contract_usages_describe(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "describe")
}

/// ```typescript
/// analyzeJavaScriptFile(file: JavaScriptSourceFile, contracts: readonly SourceUsageContract[]): Promise<JavaScriptUsageMap | undefined>
/// ```
pub fn analyze_java_script_file(
    _file_1: &serde_json::Value,
    _contracts_2: &[crate::types::SourceUsageContract],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeJavaScriptFile")
}

/// ```typescript
/// occurrencesOf()
/// ```
pub fn analyze_java_script_file_occurrences_of() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "occurrencesOf")
}

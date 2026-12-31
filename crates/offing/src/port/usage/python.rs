//! Scaffold for `src/usage/python.ts`.

const SOURCE: &str = "src/usage/python.ts";

/// ```typescript
/// rebindImportedAliases(budget: BindingBudget<Node>): void
/// ```
pub fn rebind_imported_aliases(_budget_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "rebindImportedAliases")
}

/// ```typescript
/// callback_39_45(candidate)
/// ```
pub fn rebind_imported_aliases_callback_39_45(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_45")
}

/// ```typescript
/// chainOf(node: Node): Chain | undefined
/// ```
pub fn chain_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "chainOf")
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
/// argumentOptions(args: Node | null): Map<string, Node>[]
/// ```
pub fn argument_options(
    _args_1: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "argumentOptions")
}

/// ```typescript
/// callback_82_37(argument)
/// ```
pub fn argument_options_callback_82_37(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_37")
}

/// ```typescript
/// namesADeclaration(node: Node): boolean
/// ```
pub fn names_a_declaration(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "namesADeclaration")
}

/// ```typescript
/// moduleMatches(actual: string, expected: string): boolean
/// ```
pub fn module_matches(_actual_1: &str, _expected_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "moduleMatches")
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
/// indexMatches(query: Query, root: Node, budget: BindingBudget<Node>): { references: Map<number, ModuleReference>; classCandidates: Node[] }
/// ```
pub fn index_matches(
    _query_1: &serde_json::Value,
    _root_2: &serde_json::Value,
    _budget_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexMatches")
}

/// ```typescript
/// isCalleeOrReceiver(node: Node): boolean
/// ```
pub fn is_callee_or_receiver(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCalleeOrReceiver")
}

/// ```typescript
/// pythonOccurrences(root: Node, callees: readonly Node[], wantsReferences: boolean): SymbolOccurrence[]
/// ```
pub fn python_occurrences(
    _root_1: &serde_json::Value,
    _callees_2: &[serde_json::Value],
    _wants_references_3: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonOccurrences")
}

/// ```typescript
/// importUsages(module: string, scope: PythonScope, usages: UsageList): void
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
/// callUsages(matcher: CallUsageMatcher, scope: PythonScope, usages: UsageList): void
/// ```
pub fn call_usages(
    _matcher_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _usages_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "callUsages")
}

/// ```typescript
/// callback_269_42(binding)
/// ```
pub fn call_usages_callback_269_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_269_42")
}

/// ```typescript
/// methodUsages(matcher: SymbolUsageMatcher, scope: PythonScope, usages: UsageList): void
/// ```
pub fn method_usages(
    _matcher_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
    _usages_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "methodUsages")
}

/// ```typescript
/// contractUsages(contract: SourceUsageContract, scope: PythonScope): SourceUsage[]
/// ```
pub fn contract_usages(
    _contract_1: &crate::types::SourceUsageContract,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::SourceUsage>> {
    crate::stub(SOURCE, "contractUsages")
}

/// ```typescript
/// callback_311_32(matcher)
/// ```
pub fn contract_usages_callback_311_32(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_311_32")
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
/// callback_319_40(candidate)
/// ```
pub fn contract_usages_callback_319_40(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_319_40")
}

/// ```typescript
/// analyzePythonFile(file: PythonSourceFile, contracts: readonly SourceUsageContract[]): Promise<PythonUsageMap | undefined>
/// ```
pub fn analyze_python_file(
    _file_1: &serde_json::Value,
    _contracts_2: &[crate::types::SourceUsageContract],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzePythonFile")
}

/// ```typescript
/// pythonScope(file: PythonSourceFile, root: Node, budget: BindingBudget<Node>, references: ReadonlyMap<number, ModuleReference>, classCandidates: readonly Node[], contracts: readonly SourceUsageContract[]): PythonScope
/// ```
pub fn python_scope(
    _file_1: &serde_json::Value,
    _root_2: &serde_json::Value,
    _budget_3: &serde_json::Value,
    _references_4: &serde_json::Value,
    _class_candidates_5: &[serde_json::Value],
    _contracts_6: &[crate::types::SourceUsageContract],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pythonScope")
}

/// ```typescript
/// callback_365_28(node)
/// ```
pub fn python_scope_callback_365_28(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_365_28")
}

/// ```typescript
/// callback_365_82(node)
/// ```
pub fn python_scope_callback_365_82(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_365_82")
}

/// ```typescript
/// occurrencesOf()
/// ```
pub fn python_scope_occurrences_of() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "occurrencesOf")
}

/// ```typescript
/// isInsideTestcaseClass(node: Node, testcaseClassIds: ReadonlySet<number>): boolean
/// ```
pub fn is_inside_testcase_class(
    _node_1: &serde_json::Value,
    _testcase_class_ids_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isInsideTestcaseClass")
}

/// ```typescript
/// isTestcaseClass(node: Node, bindings: readonly Binding[]): boolean
/// ```
pub fn is_testcase_class(
    _node_1: &serde_json::Value,
    _bindings_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTestcaseClass")
}

/// ```typescript
/// callback_394_43(base)
/// ```
pub fn is_testcase_class_callback_394_43(
    _base_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_394_43")
}

/// ```typescript
/// isTestcaseBase(node: Node, bindings: readonly Binding[]): boolean
/// ```
pub fn is_testcase_base(
    _node_1: &serde_json::Value,
    _bindings_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTestcaseBase")
}

/// ```typescript
/// callback_401_7(binding)
/// ```
pub fn is_testcase_base_callback_401_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_401_7")
}

/// ```typescript
/// callback_409_5(binding)
/// ```
pub fn is_testcase_base_callback_409_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_409_5")
}

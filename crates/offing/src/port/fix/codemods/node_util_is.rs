//! Scaffold for `src/fix/codemods/node-util-is.ts`.

const SOURCE: &str = "src/fix/codemods/node-util-is.ts";

/// ```typescript
/// matchers(symbol: string): UsageMatcher[]
/// ```
pub fn matchers(_symbol_1: &str) -> crate::StubResult<Vec<crate::types::UsageMatcher>> {
    crate::stub(SOURCE, "matchers")
}

/// ```typescript
/// callback_219_20({ id })
/// ```
pub fn callback_219_20(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_20")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_221_64(path, fileTargets)
/// ```
pub fn plan_callback_221_64(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_64")
}

/// ```typescript
/// planFile(root: string, path: string, fileTargets: readonly Target[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _file_targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// editsForFile(fileTargets: readonly Target[], root: Node, source: string, refuse: Refuse | undefined): Edit[]
/// ```
pub fn edits_for_file(
    _file_targets_1: &[serde_json::Value],
    _root_2: &serde_json::Value,
    _source_3: &str,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "editsForFile")
}

/// ```typescript
/// callback_263_49(candidate)
/// ```
pub fn edits_for_file_callback_263_49(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_263_49")
}

/// ```typescript
/// targetsFor(result: ScanResult): Promise<Target[]>
/// ```
pub fn targets_for(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "targetsFor")
}

/// ```typescript
/// matchers(rule)
/// ```
pub fn targets_for_matchers(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchers")
}

/// ```typescript
/// finding(rule, usage)
/// ```
pub fn targets_for_finding(
    _rule_1: &serde_json::Value,
    _usage_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finding")
}

/// ```typescript
/// rewriteFor(target: Target, calls: Map<number, Node[]>, targetOffsets: ReadonlySet<number>, context: FileContext, source: string): Edit | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _calls_2: &serde_json::Value,
    _target_offsets_3: &serde_json::Value,
    _context_4: &serde_json::Value,
    _source_5: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// rewriteCall(call: Node, rule: Rule, targetOffsets: ReadonlySet<number>, context: FileContext, source: string): Edit | { reason: string } | undefined
/// ```
pub fn rewrite_call(
    _call_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _target_offsets_3: &serde_json::Value,
    _context_4: &serde_json::Value,
    _source_5: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rewriteCall")
}

/// ```typescript
/// resolveTargetCallee(call: Node, rule: Rule, context: FileContext, source: string): Callee | { reason: string } | undefined
/// ```
pub fn resolve_target_callee(
    _call_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _context_3: &serde_json::Value,
    _source_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resolveTargetCallee")
}

/// ```typescript
/// checkedArgument(call: Node, rule: Rule, targetOffsets: ReadonlySet<number>): { argument: Node } | { reason: string }
/// ```
pub fn checked_argument(
    _call_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _target_offsets_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedArgument")
}

/// ```typescript
/// callback_370_44(value): value is Node
/// ```
pub fn checked_argument_callback_370_44(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_370_44")
}

/// ```typescript
/// render(rule: Rule, argument: string, util: string | undefined): string
/// ```
pub fn render(
    _rule_1: &serde_json::Value,
    _argument_2: &str,
    _util_3: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "render")
}

/// ```typescript
/// nestedTarget(call: Node, offsets: ReadonlySet<number>): boolean
/// ```
pub fn nested_target(
    _call_1: &serde_json::Value,
    _offsets_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nestedTarget")
}

/// ```typescript
/// resolveCallee(callee: Node, bindings: ReadonlyMap<string, string>): Callee | undefined
/// ```
pub fn resolve_callee(
    _callee_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resolveCallee")
}

/// ```typescript
/// addBinding(bindings: Bindings, local: string, imported: string): void
/// ```
pub fn add_binding(
    _bindings_1: &serde_json::Value,
    _local_2: &str,
    _imported_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addBinding")
}

/// ```typescript
/// utilBindings(root: Node): Bindings
/// ```
pub fn util_bindings(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "utilBindings")
}

/// ```typescript
/// addImportBindings(statement: Node, bindings: Bindings): void
/// ```
pub fn add_import_bindings(
    _statement_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addImportBindings")
}

/// ```typescript
/// callback_445_75(child)
/// ```
pub fn add_import_bindings_callback_445_75(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_445_75")
}

/// ```typescript
/// callback_447_47(child)
/// ```
pub fn add_import_bindings_callback_447_47(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_447_47")
}

/// ```typescript
/// addImportClause(child: Node, bindings: Bindings): void
/// ```
pub fn add_import_clause(
    _child_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addImportClause")
}

/// ```typescript
/// addNamespaceImport(node: Node, bindings: Bindings): void
/// ```
pub fn add_namespace_import(
    _node_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addNamespaceImport")
}

/// ```typescript
/// callback_461_41(candidate)
/// ```
pub fn add_namespace_import_callback_461_41(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_461_41")
}

/// ```typescript
/// addNamedImports(node: Node, bindings: Bindings): void
/// ```
pub fn add_named_imports(
    _node_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addNamedImports")
}

/// ```typescript
/// addDeclaratorBindings(declarator: Node, bindings: Bindings): void
/// ```
pub fn add_declarator_bindings(
    _declarator_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addDeclaratorBindings")
}

/// ```typescript
/// addAliasBindings(root: Node, bindings: Bindings): void
/// ```
pub fn add_alias_bindings(
    _root_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addAliasBindings")
}

/// ```typescript
/// addAliasPass(root: Node, bindings: Bindings): boolean
/// ```
pub fn add_alias_pass(
    _root_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "addAliasPass")
}

/// ```typescript
/// aliasTarget(value: Node | null | undefined, bindings: ReadonlyMap<string, string>): string | undefined
/// ```
pub fn alias_target(
    _value_1: Option<&serde_json::Value>,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "aliasTarget")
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
/// reassignedNames(root: Node): Set<string>
/// ```
pub fn reassigned_names(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reassignedNames")
}

/// ```typescript
/// namespaceBinding(bindings: ReadonlyMap<string, string>, reassigned: ReadonlySet<string>): string | undefined
/// ```
pub fn namespace_binding(
    _bindings_1: &serde_json::Value,
    _reassigned_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "namespaceBinding")
}

/// ```typescript
/// callback_564_18()
/// ```
pub fn callback_564_18() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_564_18")
}

/// ```typescript
/// callback_565_12()
/// ```
pub fn callback_565_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_565_12")
}

/// ```typescript
/// durableReference(node: Node): boolean
/// ```
pub fn durable_reference(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "durableReference")
}

/// ```typescript
/// durableMember(node: Node): boolean
/// ```
pub fn durable_member(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "durableMember")
}

/// ```typescript
/// durableSubscript(node: Node): boolean
/// ```
pub fn durable_subscript(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "durableSubscript")
}

/// ```typescript
/// durableWrapped(node: Node): boolean
/// ```
pub fn durable_wrapped(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "durableWrapped")
}

/// ```typescript
/// callback_600_41(child)
/// ```
pub fn durable_wrapped_callback_600_41(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_600_41")
}

/// ```typescript
/// argumentText(node: Node, source: string): string
/// ```
pub fn argument_text(_node_1: &serde_json::Value, _source_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "argumentText")
}

/// ```typescript
/// needsParentheses(call: Node): boolean
/// ```
pub fn needs_parentheses(_call_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "needsParentheses")
}

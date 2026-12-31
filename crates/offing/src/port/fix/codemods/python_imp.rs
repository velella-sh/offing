//! Scaffold for `src/fix/codemods/python-imp.ts`.

const SOURCE: &str = "src/fix/codemods/python-imp.ts";

/// ```typescript
/// callback_131_20({ id })
/// ```
pub fn callback_131_20(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_20")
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
/// callback_133_64(path, fileTargets)
/// ```
pub fn plan_callback_133_64(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_64")
}

/// ```typescript
/// planPath(repositoryRoot: string, path: string, fileTargets: readonly Target[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_path(
    _repository_root_1: &str,
    _path_2: &str,
    _file_targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planPath")
}

/// ```typescript
/// planSource(path: string, root: Node, source: string, fileTargets: readonly Target[], refuse: Refuse | undefined): FilePatch | undefined
/// ```
pub fn plan_source(
    _path_1: &str,
    _root_2: &serde_json::Value,
    _source_3: &str,
    _file_targets_4: &[serde_json::Value],
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planSource")
}

/// ```typescript
/// callback_183_58(module)
/// ```
pub fn plan_source_callback_183_58(
    _module_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_58")
}

/// ```typescript
/// rewritesFor(fileTargets: readonly Target[], calls: Map<number, Node[]>, source: string, imports: Imports, refuse: Refuse | undefined): Rewrites
/// ```
pub fn rewrites_for(
    _file_targets_1: &[serde_json::Value],
    _calls_2: &serde_json::Value,
    _source_3: &str,
    _imports_4: &serde_json::Value,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewritesFor")
}

/// ```typescript
/// callback_204_49(candidate)
/// ```
pub fn rewrites_for_callback_204_49(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_204_49")
}

/// ```typescript
/// matchers(rule: Rule): UsageMatcher[]
/// ```
pub fn matchers(_rule_1: &serde_json::Value) -> crate::StubResult<Vec<crate::types::UsageMatcher>> {
    crate::stub(SOURCE, "matchers")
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
/// rewriteFor(target: Target, calls: Map<number, Node[]>, source: string): { edit: Edit; calleeStart: number } | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _calls_2: &serde_json::Value,
    _source_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// callback_266_33(argument): argument is Node
/// ```
pub fn rewrite_for_callback_266_33(_argument_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_266_33")
}

/// ```typescript
/// checkArguments(rule: Rule, args: readonly Node[]): { reason: string } | { ok: true }
/// ```
pub fn check_arguments(
    _rule_1: &serde_json::Value,
    _args_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkArguments")
}

/// ```typescript
/// inspectImports(root: Node, source: string): Imports
/// ```
pub fn inspect_imports(
    _root_1: &serde_json::Value,
    _source_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectImports")
}

/// ```typescript
/// callback_317_11(node)
/// ```
pub fn inspect_imports_callback_317_11(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_11")
}

/// ```typescript
/// callback_327_45(child): child is Node
/// ```
pub fn inspect_imports_callback_327_45(_child_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_327_45")
}

/// ```typescript
/// callback_329_7(child)
/// ```
pub fn inspect_imports_callback_329_7(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_329_7")
}

/// ```typescript
/// callback_337_36(child)
/// ```
pub fn inspect_imports_callback_337_36(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_36")
}

/// ```typescript
/// callback_339_34(child)
/// ```
pub fn inspect_imports_callback_339_34(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_339_34")
}

/// ```typescript
/// importedModules(root: Node): Set<string>
/// ```
pub fn imported_modules(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "importedModules")
}

/// ```typescript
/// isImported(module: string, existing: ReadonlySet<string>): boolean
/// ```
pub fn is_imported(_module_1: &str, _existing_2: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isImported")
}

/// ```typescript
/// callback_384_31(name)
/// ```
pub fn is_imported_callback_384_31(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_384_31")
}

/// ```typescript
/// hasRemainingImpReference(root: Node, rewritten: ReadonlySet<number>): boolean
/// ```
pub fn has_remaining_imp_reference(
    _root_1: &serde_json::Value,
    _rewritten_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasRemainingImpReference")
}

/// ```typescript
/// insideImport(node: Node): boolean
/// ```
pub fn inside_import(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "insideImport")
}

/// ```typescript
/// importEditFor(statement: Node, additions: readonly string[], remaining: boolean, source: string): Edit | undefined
/// ```
pub fn import_edit_for(
    _statement_1: &serde_json::Value,
    _additions_2: &[String],
    _remaining_3: bool,
    _source_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "importEditFor")
}

/// ```typescript
/// callback_420_31(module)
/// ```
pub fn import_edit_for_callback_420_31(
    _module_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_420_31")
}

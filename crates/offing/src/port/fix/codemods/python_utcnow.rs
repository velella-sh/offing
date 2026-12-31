//! Scaffold for `src/fix/codemods/python-utcnow.ts`.

const SOURCE: &str = "src/fix/codemods/python-utcnow.ts";

/// ```typescript
/// callback_50_20({ id })
/// ```
pub fn callback_50_20(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_20")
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
/// callback_52_64(path, fileTargets)
/// ```
pub fn plan_callback_52_64(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_64")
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
/// rewriteSource(root: Node, before: string, fileTargets: readonly Target[], refuse: Refuse | undefined): string | undefined
/// ```
pub fn rewrite_source(
    _root_1: &serde_json::Value,
    _before_2: &str,
    _file_targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rewriteSource")
}

/// ```typescript
/// callback_102_49(candidate)
/// ```
pub fn rewrite_source_callback_102_49(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_49")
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
/// inspectDatetimeImports(root: Node): Imports
/// ```
pub fn inspect_datetime_imports(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectDatetimeImports")
}

/// ```typescript
/// inspectModuleImport(statement: Node, imports: Imports): void
/// ```
pub fn inspect_module_import(
    _statement_1: &serde_json::Value,
    _imports_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "inspectModuleImport")
}

/// ```typescript
/// inspectFromImport(statement: Node, imports: Imports): void
/// ```
pub fn inspect_from_import(
    _statement_1: &serde_json::Value,
    _imports_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "inspectFromImport")
}

/// ```typescript
/// callback_192_9(child)
/// ```
pub fn inspect_from_import_callback_192_9(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_9")
}

/// ```typescript
/// callback_196_36(child)
/// ```
pub fn inspect_from_import_callback_196_36(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_196_36")
}

/// ```typescript
/// inspectDatetimeName(statement: Node, child: Node, imports: Imports): void
/// ```
pub fn inspect_datetime_name(
    _statement_1: &serde_json::Value,
    _child_2: &serde_json::Value,
    _imports_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "inspectDatetimeName")
}

/// ```typescript
/// bindsName(node: Node, name: string): boolean
/// ```
pub fn binds_name(_node_1: &serde_json::Value, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "bindsName")
}

/// ```typescript
/// bindsTimezoneOutsideDatetimeImports(root: Node): boolean
/// ```
pub fn binds_timezone_outside_datetime_imports(
    _root_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "bindsTimezoneOutsideDatetimeImports")
}

/// ```typescript
/// isTimezoneName(node: Node | null | undefined): boolean
/// ```
pub fn is_timezone_name(_node_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTimezoneName")
}

/// ```typescript
/// assignsTimezone(root: Node): boolean
/// ```
pub fn assigns_timezone(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "assignsTimezone")
}

/// ```typescript
/// callback_251_11(node)
/// ```
pub fn assigns_timezone_callback_251_11(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_11")
}

/// ```typescript
/// definesTimezone(root: Node): boolean
/// ```
pub fn defines_timezone(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "definesTimezone")
}

/// ```typescript
/// callback_258_11(node)
/// ```
pub fn defines_timezone_callback_258_11(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_11")
}

/// ```typescript
/// parameterNamesTimezone(root: Node): boolean
/// ```
pub fn parameter_names_timezone(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "parameterNamesTimezone")
}

/// ```typescript
/// callback_265_11(node)
/// ```
pub fn parameter_names_timezone_callback_265_11(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_265_11")
}

/// ```typescript
/// callback_266_40(parameter)
/// ```
pub fn parameter_names_timezone_callback_265_11_callback_266_40(
    _parameter_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_266_40")
}

/// ```typescript
/// parameterName(parameter: Node): Node | null | undefined
/// ```
pub fn parameter_name(
    _parameter_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parameterName")
}

/// ```typescript
/// asAliasNamesTimezone(root: Node): boolean
/// ```
pub fn as_alias_names_timezone(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "asAliasNamesTimezone")
}

/// ```typescript
/// callback_281_52(node)
/// ```
pub fn as_alias_names_timezone_callback_281_52(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_281_52")
}

/// ```typescript
/// declaresTimezoneGlobal(root: Node): boolean
/// ```
pub fn declares_timezone_global(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "declaresTimezoneGlobal")
}

/// ```typescript
/// callback_288_11(node)
/// ```
pub fn declares_timezone_global_callback_288_11(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_11")
}

/// ```typescript
/// callback_288_54(child)
/// ```
pub fn declares_timezone_global_callback_288_11_callback_288_54(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_54")
}

/// ```typescript
/// shapeFor(imports: Imports): Shape | undefined
/// ```
pub fn shape_for(_imports_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "shapeFor")
}

/// ```typescript
/// shapeProblem(imports: Imports, shape: Shape | undefined): string | undefined
/// ```
pub fn shape_problem(
    _imports_1: &serde_json::Value,
    _shape_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "shapeProblem")
}

/// ```typescript
/// receiverOf(call: Node): Node | undefined
/// ```
pub fn receiver_of(_call_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "receiverOf")
}

/// ```typescript
/// rewriteFor(target: Target, calls: Map<number, Node[]>, shape: Shape, source: string): { edits: Edit[] } | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _calls_2: &serde_json::Value,
    _shape_3: &serde_json::Value,
    _source_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// callback_362_32(candidate)
/// ```
pub fn rewrite_for_callback_362_32(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_362_32")
}

/// ```typescript
/// utcnowEdits(call: Node, callee: Node, args: Node, shape: Shape): Edit[]
/// ```
pub fn utcnow_edits(
    _call_1: &serde_json::Value,
    _callee_2: &serde_json::Value,
    _args_3: &serde_json::Value,
    _shape_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "utcnowEdits")
}

/// ```typescript
/// utcfromtimestampEdits(call: Node, callee: Node, args: Node, shape: Shape): Edit[]
/// ```
pub fn utcfromtimestamp_edits(
    _call_1: &serde_json::Value,
    _callee_2: &serde_json::Value,
    _args_3: &serde_json::Value,
    _shape_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "utcfromtimestampEdits")
}

/// ```typescript
/// checkArguments(rule: Rule, args: Node): { reason: string } | { ok: true }
/// ```
pub fn check_arguments(
    _rule_1: &serde_json::Value,
    _args_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkArguments")
}

/// ```typescript
/// timezoneEditFor(statement: Node): Edit
/// ```
pub fn timezone_edit_for(_statement_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "timezoneEditFor")
}

/// ```typescript
/// callback_424_5(child): child is Node
/// ```
pub fn timezone_edit_for_callback_424_5(_child_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_424_5")
}

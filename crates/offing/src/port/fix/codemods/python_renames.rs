//! Scaffold for `src/fix/codemods/python-renames.ts`.

const SOURCE: &str = "src/fix/codemods/python-renames.ts";

/// ```typescript
/// callback_92_32({ id })
/// ```
pub fn callback_92_32(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_32")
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
/// callback_97_33(path, fileTargets)
/// ```
pub fn plan_callback_97_33(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_33")
}

/// ```typescript
/// planPath(repositoryRoot: string, path: string, fileTargets: readonly Target[], isUnittestPath: boolean, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_path(
    _repository_root_1: &str,
    _path_2: &str,
    _file_targets_3: &[serde_json::Value],
    _is_unittest_path_4: bool,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planPath")
}

/// ```typescript
/// editsFor(fileTargets: readonly Target[], index: FileIndex, root: Node, source: string, refuse: Refuse | undefined): Edit[]
/// ```
pub fn edits_for(
    _file_targets_1: &[serde_json::Value],
    _index_2: &serde_json::Value,
    _root_3: &serde_json::Value,
    _source_4: &str,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// callback_143_49(candidate)
/// ```
pub fn edits_for_callback_143_49(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_49")
}

/// ```typescript
/// moduleMatchers(rename: ModuleRename): UsageMatcher[]
/// ```
pub fn module_matchers(
    _rename_1: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::UsageMatcher>> {
    crate::stub(SOURCE, "moduleMatchers")
}

/// ```typescript
/// targetsFor(root: string, result: ScanResult): Promise<{ targets: Target[]; unittestPaths: Set<string> }>
/// ```
pub fn targets_for(
    _root_1: &str,
    _result_2: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetsFor")
}

/// ```typescript
/// callback_167_41(rename)
/// ```
pub fn targets_for_callback_167_41(
    _rename_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_41")
}

/// ```typescript
/// callback_168_40(id)
/// ```
pub fn targets_for_callback_168_40(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_40")
}

/// ```typescript
/// callback_168_76(finding)
/// ```
pub fn targets_for_callback_168_40_callback_168_76(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_76")
}

/// ```typescript
/// callback_170_43(analysis)
/// ```
pub fn targets_for_callback_170_43(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_43")
}

/// ```typescript
/// callback_172_79(usage)
/// ```
pub fn targets_for_callback_172_79(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_79")
}

/// ```typescript
/// usageContracts(): { id: string; matchers: UsageMatcher[] }[]
/// ```
pub fn usage_contracts() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "usageContracts")
}

/// ```typescript
/// callback_178_26(rename)
/// ```
pub fn usage_contracts_callback_178_26(
    _rename_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_26")
}

/// ```typescript
/// callback_182_9(alias): UsageMatcher
/// ```
pub fn usage_contracts_callback_182_9(
    _alias_1: &serde_json::Value,
) -> crate::StubResult<crate::types::UsageMatcher> {
    crate::stub(SOURCE, "callback_182_9")
}

/// ```typescript
/// moduleTargets(reported: ReadonlyMap<string, Finding[]>, byContract: ReadonlyMap<string, SourceUsage[]>): Target[]
/// ```
pub fn module_targets(
    _reported_1: &serde_json::Value,
    _by_contract_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "moduleTargets")
}

/// ```typescript
/// moduleTarget(rename: ModuleRename, usage: SourceUsage, finding?: Finding): Target
/// ```
pub fn module_target(
    _rename_1: &serde_json::Value,
    _usage_2: &crate::types::SourceUsage,
    _finding_3: Option<&crate::types::Finding>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "moduleTarget")
}

/// ```typescript
/// aliasTargets(reported: ReadonlyMap<string, Finding[]>, byContract: ReadonlyMap<string, SourceUsage[]>): Target[]
/// ```
pub fn alias_targets(
    _reported_1: &serde_json::Value,
    _by_contract_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "aliasTargets")
}

/// ```typescript
/// add(usage: SourceUsage, finding?: Finding): void
/// ```
pub fn alias_targets_add(
    _usage_1: &crate::types::SourceUsage,
    _finding_2: Option<&crate::types::Finding>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// aliasFor(usage: SourceUsage): Alias | undefined
/// ```
pub fn alias_for(
    _usage_1: &crate::types::SourceUsage,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "aliasFor")
}

/// ```typescript
/// callback_256_23(alias)
/// ```
pub fn alias_for_callback_256_23(
    _alias_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_256_23")
}

/// ```typescript
/// indexFile(root: Node): FileIndex
/// ```
pub fn index_file(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexFile")
}

/// ```typescript
/// add(map: Map<number, Node[]>, key: number, call: Node): void
/// ```
pub fn index_file_add(
    _map_1: &serde_json::Value,
    _key_2: f64,
    _call_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// rewriteFor(target: Target, index: FileIndex, root: Node, source: string): { edits: Edit[] } | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _root_3: &serde_json::Value,
    _source_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// rewriteAlias(alias: Alias, index: FileIndex, offset: number): { edits: Edit[] } | { reason: string }
/// ```
pub fn rewrite_alias(
    _alias_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _offset_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteAlias")
}

/// ```typescript
/// rewriteModuleRename(rename: ModuleRename, index: FileIndex, root: Node, offset: number): { edits: Edit[] } | { reason: string }
/// ```
pub fn rewrite_module_rename(
    _rename_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _root_3: &serde_json::Value,
    _offset_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteModuleRename")
}

/// ```typescript
/// rewriteImportedName(rename: ModuleRename, root: Node, identifier: Node): { edits: Edit[] } | { reason: string }
/// ```
pub fn rewrite_imported_name(
    _rename_1: &serde_json::Value,
    _root_2: &serde_json::Value,
    _identifier_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteImportedName")
}

/// ```typescript
/// directImportsFor(root: Node, rename: ModuleRename): Edit[]
/// ```
pub fn direct_imports_for(
    _root_1: &serde_json::Value,
    _rename_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "directImportsFor")
}

/// ```typescript
/// refuseAliasesOutsideTestcase(path: string, root: Node, source: string, testcase: ReadonlySet<number>, refuse: Refuse | undefined): void
/// ```
pub fn refuse_aliases_outside_testcase(
    _path_1: &str,
    _root_2: &serde_json::Value,
    _source_3: &str,
    _testcase_4: &serde_json::Value,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseAliasesOutsideTestcase")
}

/// ```typescript
/// unittestBindings(root: Node): UnittestBindings
/// ```
pub fn unittest_bindings(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unittestBindings")
}

/// ```typescript
/// bindModuleImport(statement: Node, bindings: UnittestBindings): void
/// ```
pub fn bind_module_import(
    _statement_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "bindModuleImport")
}

/// ```typescript
/// bindNameImport(statement: Node, bindings: UnittestBindings): void
/// ```
pub fn bind_name_import(
    _statement_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "bindNameImport")
}

/// ```typescript
/// bindImportedName(child: Node, bindings: UnittestBindings): void
/// ```
pub fn bind_imported_name(
    _child_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "bindImportedName")
}

/// ```typescript
/// aliasNamed(callee: Node, bindings: UnittestBindings): Alias | undefined
/// ```
pub fn alias_named(
    _callee_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "aliasNamed")
}

/// ```typescript
/// callback_526_25(candidate)
/// ```
pub fn alias_named_callback_526_25(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_526_25")
}

/// ```typescript
/// callback_530_51(candidate)
/// ```
pub fn alias_named_callback_530_51(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_530_51")
}

/// ```typescript
/// callback_531_39(candidate)
/// ```
pub fn alias_named_callback_531_39(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_531_39")
}

/// ```typescript
/// testcaseClassIds(root: Node): Set<number>
/// ```
pub fn testcase_class_ids(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "testcaseClassIds")
}

/// ```typescript
/// callback_542_41(base)
/// ```
pub fn testcase_class_ids_callback_542_41(
    _base_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_542_41")
}

/// ```typescript
/// isTestcaseBase(node: Node, bindings: UnittestBindings): boolean
/// ```
pub fn is_testcase_base(
    _node_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTestcaseBase")
}

/// ```typescript
/// insideTestcase(node: Node, testcase: ReadonlySet<number>): boolean
/// ```
pub fn inside_testcase(
    _node_1: &serde_json::Value,
    _testcase_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "insideTestcase")
}

/// ```typescript
/// chainOf(node: Node): { head: Node; path: string[] } | undefined
/// ```
pub fn chain_of(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "chainOf")
}

/// ```typescript
/// unwrap(node: Node | null): Node | undefined
/// ```
pub fn unwrap(_node_1: Option<&serde_json::Value>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "unwrap")
}

/// ```typescript
/// moduleMatches(actual: string, expected: string): boolean
/// ```
pub fn module_matches(_actual_1: &str, _expected_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "moduleMatches")
}

/// ```typescript
/// dedupe(edits: readonly Edit[]): Edit[]
/// ```
pub fn dedupe(_edits_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dedupe")
}

/// ```typescript
/// callback_597_23(edit)
/// ```
pub fn dedupe_callback_597_23(_edit_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_597_23")
}

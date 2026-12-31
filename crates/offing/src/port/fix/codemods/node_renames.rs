//! Scaffold for `src/fix/codemods/node-renames.ts`.

const SOURCE: &str = "src/fix/codemods/node-renames.ts";

/// ```typescript
/// callMatchers(module: string, symbol: string): UsageMatcher[]
/// ```
pub fn call_matchers(
    _module_1: &str,
    _symbol_2: &str,
) -> crate::StubResult<Vec<crate::types::UsageMatcher>> {
    crate::stub(SOURCE, "callMatchers")
}

/// ```typescript
/// callback_101_60(rename)
/// ```
pub fn callback_101_60(_rename_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_60")
}

/// ```typescript
/// callback_113_22({ id })
/// ```
pub fn callback_113_22(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_22")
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
/// callback_118_33(path, fileTargets)
/// ```
pub fn plan_callback_118_33(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_33")
}

/// ```typescript
/// planPath(repositoryRoot: string, path: string, fileTargets: readonly Target[], hasImportPath: boolean, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_path(
    _repository_root_1: &str,
    _path_2: &str,
    _file_targets_3: &[serde_json::Value],
    _has_import_path_4: bool,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planPath")
}

/// ```typescript
/// editsFor(fileTargets: readonly Target[], root: Node, source: string, refuse: Refuse | undefined): Edit[]
/// ```
pub fn edits_for(
    _file_targets_1: &[serde_json::Value],
    _root_2: &serde_json::Value,
    _source_3: &str,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// callback_153_49(candidate)
/// ```
pub fn edits_for_callback_153_49(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_49")
}

/// ```typescript
/// languageFor(path: string, targets: readonly Target[]): "javascript" | "typescript"
/// ```
pub fn language_for(_path_1: &str, _targets_2: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "languageFor")
}

/// ```typescript
/// targetsFor(result: ScanResult): Promise<{ targets: Target[]; importPaths: Set<string> }>
/// ```
pub fn targets_for(_result_1: &crate::types::ScanResult) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetsFor")
}

/// ```typescript
/// contractId(rename)
/// ```
pub fn targets_for_contract_id(
    _rename_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "contractId")
}

/// ```typescript
/// matchers(rename)
/// ```
pub fn targets_for_matchers(_rename_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchers")
}

/// ```typescript
/// finding(rename, usage)
/// ```
pub fn targets_for_finding(
    _rename_1: &serde_json::Value,
    _usage_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finding")
}

/// ```typescript
/// callback_178_33(module)
/// ```
pub fn targets_for_callback_178_33(
    _module_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_33")
}

/// ```typescript
/// callback_189_21(module)
/// ```
pub fn targets_for_callback_189_21(
    _module_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_189_21")
}

/// ```typescript
/// callback_189_79(usage)
/// ```
pub fn targets_for_callback_189_21_callback_189_79(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_189_79")
}

/// ```typescript
/// rewriteFor(target: Target, calls: Map<number, Node[]>, source: string): Edit | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _calls_2: &serde_json::Value,
    _source_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// refuseComputedAccess(path: string, root: Node, source: string, refuse: Refuse | undefined): void
/// ```
pub fn refuse_computed_access(
    _path_1: &str,
    _root_2: &serde_json::Value,
    _source_3: &str,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseComputedAccess")
}

/// ```typescript
/// callback_251_33(candidate)
/// ```
pub fn refuse_computed_access_callback_251_33(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_33")
}

/// ```typescript
/// moduleBindings(root: Node): Map<string, string>
/// ```
pub fn module_bindings(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "moduleBindings")
}

/// ```typescript
/// callback_274_77(child)
/// ```
pub fn module_bindings_callback_274_77(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_274_77")
}

/// ```typescript
/// callback_275_49(child)
/// ```
pub fn module_bindings_callback_275_49(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_275_49")
}

/// ```typescript
/// callback_282_48(candidate)
/// ```
pub fn module_bindings_callback_282_48(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_282_48")
}

/// ```typescript
/// moduleOf(node: Node, bindings: Map<string, string>): string | undefined
/// ```
pub fn module_of(
    _node_1: &serde_json::Value,
    _bindings_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "moduleOf")
}

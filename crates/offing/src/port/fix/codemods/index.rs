//! Scaffold for `src/fix/codemods/index.ts`.

const SOURCE: &str = "src/fix/codemods/index.ts";

/// ```typescript
/// compatibleRenames(activeRules: readonly RegistryV2Rule[], ecosystem: "npm" | "pypi" = "npm", ids: readonly string[] = compatibleRules): Promise<ReadonlyMap<string, PackageRename>>
/// ```
pub fn compatible_renames(
    _active_rules_1: &[serde_json::Value],
    _ecosystem_2: Option<&str>,
    _ids_3: Option<&[String]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compatibleRenames")
}

/// ```typescript
/// callback_48_18(rule)
/// ```
pub fn compatible_renames_callback_48_18(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_18")
}

/// ```typescript
/// callback_52_24(rule)
/// ```
pub fn compatible_renames_callback_52_24(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_24")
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
/// callback_83_38({ ruleId })
/// ```
pub fn plan_callback_83_38(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_38")
}

/// ```typescript
/// callback_84_42({ ruleId })
/// ```
pub fn plan_callback_84_42(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_42")
}

/// ```typescript
/// callback_92_7({ ruleId })
/// ```
pub fn plan_callback_92_7(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_7")
}

/// ```typescript
/// callback_99_39(finding)
/// ```
pub fn plan_callback_99_39(_finding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_39")
}

/// ```typescript
/// rewriteImports(root: string, edits: ReturnType<typeof renameTargets>["edits"])
/// ```
pub fn rewrite_imports(
    _root_1: &str,
    _edits_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteImports")
}

/// ```typescript
/// callback_123_47([a], [b])
/// ```
pub fn rewrite_imports_callback_123_47(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_47")
}

/// ```typescript
/// callback_131_12(line, index)
/// ```
pub fn rewrite_imports_callback_131_12(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_12")
}

/// ```typescript
/// callback_134_34([a], [b])
/// ```
pub fn rewrite_imports_callback_131_12_callback_134_34(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_34")
}

/// ```typescript
/// unpatchedImports(findings: readonly Finding[], tracked: readonly Tracked[], originals: ReadonlyMap<string, string[]>): Set<string>
/// ```
pub fn unpatched_imports(
    _findings_1: &[crate::types::Finding],
    _tracked_2: &[serde_json::Value],
    _originals_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unpatchedImports")
}

/// ```typescript
/// callback_153_15({ usages })
/// ```
pub fn unpatched_imports_callback_153_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_15")
}

/// ```typescript
/// callback_155_11({ kind, location })
/// ```
pub fn unpatched_imports_callback_153_15_callback_155_11(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_11")
}

/// ```typescript
/// callback_158_12({ id })
/// ```
pub fn unpatched_imports_callback_158_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_12")
}

/// ```typescript
/// callback_162_19({ path, line, column })
/// ```
pub fn unpatched_imports_callback_162_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_19")
}

/// ```typescript
/// renameTargets(findings: readonly Finding[], renames: ReadonlyMap<string, PackageRename>, refuse: Refuse | undefined): { edits: Map<string, Map<number, Map<number, PackageRename>>>; tracked: Tracked[] }
/// ```
pub fn rename_targets(
    _findings_1: &[crate::types::Finding],
    _renames_2: &serde_json::Value,
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renameTargets")
}

/// ```typescript
/// callback_186_51({ kind, location: { path, line, column } })
/// ```
pub fn rename_targets_callback_186_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_186_51")
}

/// ```typescript
/// refuseUnrenamed(tracked: readonly Tracked[], originals: ReadonlyMap<string, string[]>, updated: ReadonlyMap<string, string[]>, failures: ReadonlyMap<string, string>, refuse: Refuse | undefined): void
/// ```
pub fn refuse_unrenamed(
    _tracked_1: &[serde_json::Value],
    _originals_2: &serde_json::Value,
    _updated_3: &serde_json::Value,
    _failures_4: &serde_json::Value,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseUnrenamed")
}

/// ```typescript
/// callback_215_7(usage)
/// ```
pub fn refuse_unrenamed_callback_215_7(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_215_7")
}

/// ```typescript
/// callback_219_18(usage)
/// ```
pub fn refuse_unrenamed_callback_219_18(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_18")
}

/// ```typescript
/// callback_219_60(failure)
/// ```
pub fn refuse_unrenamed_callback_219_60(
    _failure_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_60")
}

/// ```typescript
/// renameSpecifier(line: string, [column, { from, to }]: [number, PackageRename]): string
/// ```
pub fn rename_specifier(
    _line_1: &str,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renameSpecifier")
}

/// ```typescript
/// renamePythonImport(line: string, start: number, finish: number, from: string, to: string): string
/// ```
pub fn rename_python_import(
    _line_1: &str,
    _start_2: f64,
    _finish_3: f64,
    _from_4: &str,
    _to_5: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renamePythonImport")
}

/// ```typescript
/// refusalReason(usages: Usage[], originals: ReadonlyMap<string, string[]>, codemod: PackageRename): string
/// ```
pub fn refusal_reason(
    _usages_1: &[serde_json::Value],
    _originals_2: &serde_json::Value,
    _codemod_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "refusalReason")
}

/// ```typescript
/// callback_252_36({ path, line, column })
/// ```
pub fn refusal_reason_callback_252_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_252_36")
}

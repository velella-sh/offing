//! Scaffold for `src/fix/codemods/packages/index.ts`.

const SOURCE: &str = "src/fix/codemods/packages/index.ts";

/// ```typescript
/// standaloneSuccessor(rule: RegistryV2Rule | undefined, type: "npm" | "pypi"): Candidate | undefined
/// ```
pub fn standalone_successor(
    _rule_1: Option<&serde_json::Value>,
    _ts_type_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "standaloneSuccessor")
}

/// ```typescript
/// dependencyName(purl: string, type: "npm" | "pypi"): string | undefined
/// ```
pub fn dependency_name(_purl_1: &str, _ts_type_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependencyName")
}

/// ```typescript
/// packageFormat(finding: Finding): Format | undefined
/// ```
pub fn package_format(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageFormat")
}

/// ```typescript
/// manifestSource(root: string, path: string): Promise<{ text: string } | { reason: string }>
/// ```
pub fn manifest_source(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "manifestSource")
}

/// ```typescript
/// callback_61_26()
/// ```
pub fn manifest_source_callback_61_26() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_26")
}

/// ```typescript
/// callback_62_30()
/// ```
pub fn manifest_source_callback_62_30() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_30")
}

/// ```typescript
/// callback_63_27()
/// ```
pub fn manifest_source_callback_63_27() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_27")
}

/// ```typescript
/// lockRefusal(root: string, finding: Finding): Promise<string | undefined>
/// ```
pub fn lock_refusal(
    _root_1: &str,
    _finding_2: &crate::types::Finding,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lockRefusal")
}

/// ```typescript
/// callback_73_67()
/// ```
pub fn lock_refusal_callback_73_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_67")
}

/// ```typescript
/// callback_75_31(name)
/// ```
pub fn lock_refusal_callback_75_31(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_31")
}

/// ```typescript
/// callback_79_71(path)
/// ```
pub fn lock_refusal_callback_79_71(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_71")
}

/// ```typescript
/// subpathRefusal(root: string, from: string): Promise<string | undefined>
/// ```
pub fn subpath_refusal(_root_1: &str, _from_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "subpathRefusal")
}

/// ```typescript
/// callback_85_40(quote)
/// ```
pub fn subpath_refusal_callback_85_40(
    _quote_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_40")
}

/// ```typescript
/// include(language)
/// ```
pub fn subpath_refusal_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_90_63()
/// ```
pub fn subpath_refusal_callback_90_63() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_63")
}

/// ```typescript
/// callback_92_23(prefix)
/// ```
pub fn subpath_refusal_callback_92_23(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_23")
}

/// ```typescript
/// reviewedPython(): Promise<ReadonlyMap<string, PackageRename>>
/// ```
pub fn reviewed_python() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewedPython")
}

/// ```typescript
/// callback_112_18(rule)
/// ```
pub fn reviewed_python_callback_112_18(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_18")
}

/// ```typescript
/// editsFor(root: string, finding: Finding, candidate: Candidate, format: NonNullable<ReturnType<typeof packageFormat>>, context: Context): Promise<{ before: string; edits: Edit[] } | string>
/// ```
pub fn edits_for(
    _root_1: &str,
    _finding_2: &crate::types::Finding,
    _candidate_3: &serde_json::Value,
    _format_4: &serde_json::Value,
    _context_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// registry(format: Format): "npm" | "pypi"
/// ```
pub fn registry(_format_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "registry")
}

/// ```typescript
/// scriptLockRefusal(root: string, path: string): Promise<string | undefined>
/// ```
pub fn script_lock_refusal(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scriptLockRefusal")
}

/// ```typescript
/// callback_163_65()
/// ```
pub fn script_lock_refusal_callback_163_65() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_65")
}

/// ```typescript
/// buildManifestPatch(path: string, { before, edits, findings, changed }: { before: string; edits: Edit[]; findings: Finding[]; changed: boolean }, refuse: Refuse | undefined): FilePatch[]
/// ```
pub fn build_manifest_patch(
    _path_1: &str,
    _binding_2: &serde_json::Value,
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "buildManifestPatch")
}

/// ```typescript
/// callback_177_20(edit, index)
/// ```
pub fn build_manifest_patch_callback_177_20(
    _edit_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_177_20")
}

/// ```typescript
/// planManifestReplacements(result: ScanResult, npmRules: readonly RegistryV2Rule[], npm: ReadonlyMap<string, PackageRename>, skippedImports: ReadonlySet<string>, refuse: Refuse | undefined): Promise<FilePatch[]>
/// ```
pub fn plan_manifest_replacements(
    _result_1: &crate::types::ScanResult,
    _npm_rules_2: &[serde_json::Value],
    _npm_3: &serde_json::Value,
    _skipped_imports_4: &serde_json::Value,
    _refuse_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planManifestReplacements")
}

/// ```typescript
/// callback_193_42({ ruleId })
/// ```
pub fn plan_manifest_replacements_callback_193_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_42")
}

/// ```typescript
/// callback_204_18({ id })
/// ```
pub fn plan_manifest_replacements_callback_204_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_204_18")
}

/// ```typescript
/// callback_219_37([path, group])
/// ```
pub fn plan_manifest_replacements_callback_219_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_37")
}

/// ```typescript
/// uniqueEdits(edits: Edit[]): Edit[]
/// ```
pub fn unique_edits(_edits_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "uniqueEdits")
}

/// ```typescript
/// callback_223_34(a, b)
/// ```
pub fn unique_edits_callback_223_34(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_34")
}

/// ```typescript
/// callback_225_5(edit, index)
/// ```
pub fn unique_edits_callback_225_5(
    _edit_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_5")
}

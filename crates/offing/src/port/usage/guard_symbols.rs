//! Scaffold for `src/usage/guard-symbols.ts`.

const SOURCE: &str = "src/usage/guard-symbols.ts";

/// ```typescript
/// dottedName(node: Node | null, depth = 0): string | undefined
/// ```
pub fn dotted_name(
    _node_1: Option<&serde_json::Value>,
    _depth_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dottedName")
}

/// ```typescript
/// callback_56_43(child)
/// ```
pub fn dotted_name_callback_56_43(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_43")
}

/// ```typescript
/// singleModule(imports: readonly GuardImport[], ...kinds: GuardImport["kind"][]): string | undefined
/// ```
pub fn single_module(
    _imports_1: &[serde_json::Value],
    _kinds_2: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "singleModule")
}

/// ```typescript
/// callback_64_42({ kind })
/// ```
pub fn single_module_callback_64_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_42")
}

/// ```typescript
/// callback_64_82({ module })
/// ```
pub fn single_module_callback_64_82(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_82")
}

/// ```typescript
/// sourceNames(imports: readonly GuardImport[]): SourceNames
/// ```
pub fn source_names(_imports_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sourceNames")
}

/// ```typescript
/// candidates(language: GuardLanguage, names: SourceNames, name: string, kind: GuardInvocation["kind"]): string[]
/// ```
pub fn candidates(
    _language_1: &serde_json::Value,
    _names_2: &serde_json::Value,
    _name_3: &str,
    _kind_4: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "candidates")
}

/// ```typescript
/// analyzeGuardLanguage(language: GuardLanguage, source: string, readImport: ReadImports, readCall: CallName): Promise<GuardSymbols | undefined>
/// ```
pub fn analyze_guard_language(
    _language_1: &serde_json::Value,
    _source_2: &str,
    _read_import_3: &serde_json::Value,
    _read_call_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeGuardLanguage")
}

/// ```typescript
/// callback_116_38({ name, node })
/// ```
pub fn analyze_guard_language_callback_116_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_38")
}

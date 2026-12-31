//! Scaffold for `src/snippet-runtime.ts`.

const SOURCE: &str = "src/snippet-runtime.ts";

/// ```typescript
/// goTarget(content: string): TargetDeclaration[]
/// ```
pub fn go_target(_content_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goTarget")
}

/// ```typescript
/// callback_25_51({ kind })
/// ```
pub fn go_target_callback_25_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_51")
}

/// ```typescript
/// javaTarget(content: string): TargetDeclaration[]
/// ```
pub fn java_target(_content_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "javaTarget")
}

/// ```typescript
/// callback_34_5(item)
/// ```
pub fn java_target_callback_34_5(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_5")
}

/// ```typescript
/// snippetTargetDeclarations(language: SourceLanguage, file: SnippetProjectFile)
/// ```
pub fn snippet_target_declarations(
    _language_1: &crate::types::SourceLanguage,
    _file_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "snippetTargetDeclarations")
}

/// ```typescript
/// callback_51_53({ value, line })
/// ```
pub fn snippet_target_declarations_callback_51_53(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_53")
}

/// ```typescript
/// snippetRuntimeSummary(registry: RuntimeRegistry, rule: RegistryV2Rule, path: string, declarations: readonly TargetDeclaration[]): string | undefined
/// ```
pub fn snippet_runtime_summary(
    _registry_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _path_3: &str,
    _declarations_4: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "snippetRuntimeSummary")
}

/// ```typescript
/// callback_70_40(declaration)
/// ```
pub fn snippet_runtime_summary_callback_70_40(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_40")
}

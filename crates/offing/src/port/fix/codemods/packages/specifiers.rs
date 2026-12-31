//! Scaffold for `src/fix/codemods/packages/specifiers.ts`.

const SOURCE: &str = "src/fix/codemods/packages/specifiers.ts";

/// ```typescript
/// isSpecifierFinding({ usages }: Finding): boolean
/// ```
pub fn is_specifier_finding(_binding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSpecifierFinding")
}

/// ```typescript
/// specifierRange(original: string, vers: string): string | undefined
/// ```
pub fn specifier_range(_original_1: &str, _vers_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "specifierRange")
}

/// ```typescript
/// specifierEdit(source: string, from: string, to: string, vers: string, path: string): Edit[] | string
/// ```
pub fn specifier_edit(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
    _path_5: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "specifierEdit")
}

/// ```typescript
/// callback_30_5({ registry, name })
/// ```
pub fn specifier_edit_callback_30_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_5")
}

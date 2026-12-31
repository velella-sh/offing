//! Scaffold for `src/fix/codemods/packages/npm.ts`.

const SOURCE: &str = "src/fix/codemods/packages/npm.ts";

/// ```typescript
/// properties(node: Node | undefined, names: readonly string[]): Node[]
/// ```
pub fn properties(
    _node_1: Option<&serde_json::Value>,
    _names_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "properties")
}

/// ```typescript
/// callback_10_5({ type, children })
/// ```
pub fn properties_callback_10_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_5")
}

/// ```typescript
/// packageSections(root: Node | undefined): Node[] | undefined
/// ```
pub fn package_sections(
    _root_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "packageSections")
}

/// ```typescript
/// callback_16_32(entry)
/// ```
pub fn package_sections_callback_16_32(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_32")
}

/// ```typescript
/// callback_17_27(entry)
/// ```
pub fn package_sections_callback_17_27(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_27")
}

/// ```typescript
/// callback_18_21(section)
/// ```
pub fn package_sections_callback_18_21(
    _section_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_21")
}

/// ```typescript
/// npmManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string
/// ```
pub fn npm_manifest_edit(
    _source_1: &str,
    _from_2: &str,
    _to_3: &str,
    _vers_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "npmManifestEdit")
}

/// ```typescript
/// callback_29_35(entry)
/// ```
pub fn npm_manifest_edit_callback_29_35(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_35")
}

/// ```typescript
/// callback_30_19(entry)
/// ```
pub fn npm_manifest_edit_callback_30_19(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_19")
}

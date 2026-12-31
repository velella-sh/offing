//! Scaffold for `src/detectors/dotnet/parse-msbuild.ts`.

const SOURCE: &str = "src/detectors/dotnet/parse-msbuild.ts";

/// ```typescript
/// conditioned(element: XmlElement): boolean
/// ```
pub fn conditioned(_element_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "conditioned")
}

/// ```typescript
/// named(element: XmlElement, name: string): boolean
/// ```
pub fn named(_element_1: &serde_json::Value, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "named")
}

/// ```typescript
/// targetDeclarations(element: XmlElement): TargetDeclaration[]
/// ```
pub fn target_declarations(
    _element_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "targetDeclarations")
}

/// ```typescript
/// callback_57_10(part)
/// ```
pub fn target_declarations_callback_57_10(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_10")
}

/// ```typescript
/// callback_58_13(part)
/// ```
pub fn target_declarations_callback_58_13(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_13")
}

/// ```typescript
/// callback_59_10(value)
/// ```
pub fn target_declarations_callback_59_10(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_10")
}

/// ```typescript
/// packageDeclaration(element: XmlElement, kind: PackageDeclaration["kind"]): PackageDeclaration | undefined
/// ```
pub fn package_declaration(
    _element_1: &serde_json::Value,
    _kind_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageDeclaration")
}

/// ```typescript
/// callback_68_5(candidate)
/// ```
pub fn package_declaration_callback_68_5(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_5")
}

/// ```typescript
/// applyProperty(declarations: MsbuildDeclarations, element: XmlElement): void
/// ```
pub fn apply_property(
    _declarations_1: &serde_json::Value,
    _element_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyProperty")
}

/// ```typescript
/// applyItem(declarations: MsbuildDeclarations, element: XmlElement): void
/// ```
pub fn apply_item(
    _declarations_1: &serde_json::Value,
    _element_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyItem")
}

/// ```typescript
/// parseMsbuild(contents: string): MsbuildDeclarations
/// ```
pub fn parse_msbuild(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseMsbuild")
}

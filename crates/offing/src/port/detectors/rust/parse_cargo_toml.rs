//! Scaffold for `src/detectors/rust/parse-cargo-toml.ts`.

const SOURCE: &str = "src/detectors/rust/parse-cargo-toml.ts";

/// ```typescript
/// sectionOf(table: string): { section: DependencySection; nameInTable?: never } | { section: DependencySection; name: string } | undefined
/// ```
pub fn section_of(_table_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "sectionOf")
}

/// ```typescript
/// inlineTable(value: string): Map<string, string> | undefined
/// ```
pub fn inline_table(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "inlineTable")
}

/// ```typescript
/// dependencyFrom(name: string, fields: Map<string, string>, section: DependencySection, line: number): CargoDependencyDeclaration | undefined
/// ```
pub fn dependency_from(
    _name_1: &str,
    _fields_2: &serde_json::Value,
    _section_3: &serde_json::Value,
    _line_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "dependencyFrom")
}

/// ```typescript
/// isKeyValue(entry: TomlLine): entry is KeyValueLine
/// ```
pub fn is_key_value(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isKeyValue")
}

/// ```typescript
/// isPackageTable(table: string): boolean
/// ```
pub fn is_package_table(_table_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPackageTable")
}

/// ```typescript
/// editionDeclaration(entry: KeyValueLine): CargoEditionDeclaration | undefined
/// ```
pub fn edition_declaration(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "editionDeclaration")
}

/// ```typescript
/// startDetailTable(entry: TomlLine, header: string, detail: Map<string, DetailTable>): void
/// ```
pub fn start_detail_table(
    _entry_1: &serde_json::Value,
    _header_2: &str,
    _detail_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "startDetailTable")
}

/// ```typescript
/// addDottedField(entry: KeyValueLine, section: DependencySection, detail: Map<string, DetailTable>): void
/// ```
pub fn add_dotted_field(
    _entry_1: &serde_json::Value,
    _section_2: &serde_json::Value,
    _detail_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addDottedField")
}

/// ```typescript
/// inlineDeclaration(entry: KeyValueLine, section: DependencySection): CargoDependencyDeclaration | undefined
/// ```
pub fn inline_declaration(
    _entry_1: &serde_json::Value,
    _section_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "inlineDeclaration")
}

/// ```typescript
/// collectKeyValue(entry: KeyValueLine, detail: Map<string, DetailTable>, declarations: CargoTomlDeclaration[]): void
/// ```
pub fn collect_key_value(
    _entry_1: &serde_json::Value,
    _detail_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectKeyValue")
}

/// ```typescript
/// parseCargoToml(contents: string): CargoTomlDeclaration[]
/// ```
pub fn parse_cargo_toml(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCargoToml")
}

/// ```typescript
/// callback_203_28(left, right)
/// ```
pub fn parse_cargo_toml_callback_203_28(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_28")
}

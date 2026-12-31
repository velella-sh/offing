//! Scaffold for `src/detectors/java/parse-catalog.ts`.

const SOURCE: &str = "src/detectors/java/parse-catalog.ts";

/// ```typescript
/// normalizeCatalogAlias(alias: string): string
/// ```
pub fn normalize_catalog_alias(_alias_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizeCatalogAlias")
}

/// ```typescript
/// unquoteToml(raw: string): string | undefined
/// ```
pub fn unquote_toml(_raw_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "unquoteToml")
}

/// ```typescript
/// splitTopLevel(text: string, separator: string): string[]
/// ```
pub fn split_top_level(_text_1: &str, _separator_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "splitTopLevel")
}

/// ```typescript
/// parseInlineFields(body: string): Map<string, string>
/// ```
pub fn parse_inline_fields(_body_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseInlineFields")
}

/// ```typescript
/// braceDelta(text: string): number
/// ```
pub fn brace_delta(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "braceDelta")
}

/// ```typescript
/// sectionOf(header: string): { section: RawEntry["section"]; subAlias?: string } | undefined
/// ```
pub fn section_of(_header_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "sectionOf")
}

/// ```typescript
/// addEntryFromAssignment(entries: RawEntry[], section: RawEntry["section"], alias: string, rhs: string, line: number): void
/// ```
pub fn add_entry_from_assignment(
    _entries_1: &[serde_json::Value],
    _section_2: &serde_json::Value,
    _alias_3: &str,
    _rhs_4: &str,
    _line_5: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addEntryFromAssignment")
}

/// ```typescript
/// finishPending(state: ScanState, entries: RawEntry[]): void
/// ```
pub fn finish_pending(
    _state_1: &serde_json::Value,
    _entries_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "finishPending")
}

/// ```typescript
/// processHeaderLine(state: ScanState, entries: RawEntry[], header: string, lineNumber: number): void
/// ```
pub fn process_header_line(
    _state_1: &serde_json::Value,
    _entries_2: &[serde_json::Value],
    _header_3: &str,
    _line_number_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "processHeaderLine")
}

/// ```typescript
/// processKeyValueLine(state: ScanState, entries: RawEntry[], text: string, lineNumber: number): void
/// ```
pub fn process_key_value_line(
    _state_1: &serde_json::Value,
    _entries_2: &[serde_json::Value],
    _text_3: &str,
    _line_number_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "processKeyValueLine")
}

/// ```typescript
/// collectRawEntries(rawLines: readonly string[]): RawEntry[]
/// ```
pub fn collect_raw_entries(_raw_lines_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectRawEntries")
}

/// ```typescript
/// resolveVersionField(fields: ReadonlyMap<string, string>, versions: ReadonlyMap<string, string>): string | undefined
/// ```
pub fn resolve_version_field(
    _fields_1: &serde_json::Value,
    _versions_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolveVersionField")
}

/// ```typescript
/// buildVersionsMap(entries: readonly RawEntry[]): Map<string, string>
/// ```
pub fn build_versions_map(
    _entries_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildVersionsMap")
}

/// ```typescript
/// toLibrary(entry: RawEntry, versions: ReadonlyMap<string, string>): DependencyDeclaration | undefined
/// ```
pub fn to_library(
    _entry_1: &serde_json::Value,
    _versions_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "toLibrary")
}

/// ```typescript
/// toPlugin(entry: RawEntry, versions: ReadonlyMap<string, string>): CatalogPluginDeclaration | undefined
/// ```
pub fn to_plugin(
    _entry_1: &serde_json::Value,
    _versions_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "toPlugin")
}

/// ```typescript
/// parseCatalogIndex(contents: string): CatalogIndex
/// ```
pub fn parse_catalog_index(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCatalogIndex")
}

/// ```typescript
/// parseCatalog(contents: string): CatalogDeclaration[]
/// ```
pub fn parse_catalog(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCatalog")
}

/// ```typescript
/// callback_316_21(left, right)
/// ```
pub fn parse_catalog_callback_316_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_316_21")
}

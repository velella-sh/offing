//! Scaffold for `src/detectors/dart/parse-pubspec-lock.ts`.

const SOURCE: &str = "src/detectors/dart/parse-pubspec-lock.ts";

/// ```typescript
/// constraint(text: string): string | undefined
/// ```
pub fn constraint(_text_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "constraint")
}

/// ```typescript
/// callback_74_34(term)
/// ```
pub fn constraint_callback_74_34(
    _term_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_34")
}

/// ```typescript
/// nextContentIndent(lines: string[], index: number): number | undefined
/// ```
pub fn next_content_indent(_lines_1: &[String], _index_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "nextContentIndent")
}

/// ```typescript
/// readQuoted(lines: string[], first: string, index: number, column: number): Scalar | undefined
/// ```
pub fn read_quoted(
    _lines_1: &[String],
    _first_2: &str,
    _index_3: f64,
    _column_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// readScalar(lines: string[], line: string, index: number, start: number, keyIndent: number): Scalar | undefined
/// ```
pub fn read_scalar(
    _lines_1: &[String],
    _line_2: &str,
    _index_3: f64,
    _start_4: f64,
    _key_indent_5: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readScalar")
}

/// ```typescript
/// packageDeclaration(entry: PackageEntry | undefined): PubPackageDeclaration | undefined
/// ```
pub fn package_declaration(
    _entry_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageDeclaration")
}

/// ```typescript
/// closeEntry(state: LockState): void
/// ```
pub fn close_entry(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "closeEntry")
}

/// ```typescript
/// scanTopLevel(state: LockState, lines: string[], raw: string, index: number, body: string): number | undefined
/// ```
pub fn scan_top_level(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
    _body_5: &str,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanTopLevel")
}

/// ```typescript
/// scanEntryField(state: LockState, lines: string[], raw: string, index: number, body: string, indent: number): number | undefined
/// ```
pub fn scan_entry_field(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
    _body_5: &str,
    _indent_6: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanEntryField")
}

/// ```typescript
/// scanSectionChild(state: LockState, lines: string[], raw: string, index: number, body: string, indent: number): number | undefined
/// ```
pub fn scan_section_child(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
    _body_5: &str,
    _indent_6: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanSectionChild")
}

/// ```typescript
/// scanLockLine(state: LockState, lines: string[], raw: string, index: number): number | undefined
/// ```
pub fn scan_lock_line(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanLockLine")
}

/// ```typescript
/// parsePubspecLock(contents: string): PubspecLockDeclaration[]
/// ```
pub fn parse_pubspec_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePubspecLock")
}

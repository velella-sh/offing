//! Scaffold for `src/detectors/dart/parse-pubspec.ts`.

const SOURCE: &str = "src/detectors/dart/parse-pubspec.ts";

/// ```typescript
/// constraint(text: string): string | undefined
/// ```
pub fn constraint(_text_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "constraint")
}

/// ```typescript
/// callback_77_34(term)
/// ```
pub fn constraint_callback_77_34(
    _term_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_34")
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
/// declaredKey(body: string): DeclaredKey | undefined
/// ```
pub fn declared_key(_body_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declaredKey")
}

/// ```typescript
/// recordDeclaration(state: PubspecState, name: string, value: string, line: number): void
/// ```
pub fn record_declaration(
    _state_1: &serde_json::Value,
    _name_2: &str,
    _value_3: &str,
    _line_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "recordDeclaration")
}

/// ```typescript
/// scanPubspecTopLevel(state: PubspecState, lines: string[], raw: string, index: number, body: string, key: DeclaredKey | undefined): number | undefined
/// ```
pub fn scan_pubspec_top_level(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
    _body_5: &str,
    _key_6: Option<&serde_json::Value>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanPubspecTopLevel")
}

/// ```typescript
/// scanPubspecChild(state: PubspecState, lines: string[], raw: string, index: number, key: DeclaredKey | undefined, indent: number): number | undefined
/// ```
pub fn scan_pubspec_child(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
    _key_5: Option<&serde_json::Value>,
    _indent_6: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanPubspecChild")
}

/// ```typescript
/// scanPubspecLine(state: PubspecState, lines: string[], raw: string, index: number): number | undefined
/// ```
pub fn scan_pubspec_line(
    _state_1: &serde_json::Value,
    _lines_2: &[String],
    _raw_3: &str,
    _index_4: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "scanPubspecLine")
}

/// ```typescript
/// parsePubspec(contents: string): PubspecDeclaration[]
/// ```
pub fn parse_pubspec(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePubspec")
}

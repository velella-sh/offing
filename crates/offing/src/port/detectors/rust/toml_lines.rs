//! Scaffold for `src/detectors/rust/toml-lines.ts`.

const SOURCE: &str = "src/detectors/rust/toml-lines.ts";

/// ```typescript
/// stripComment(text: string): string
/// ```
pub fn strip_comment(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripComment")
}

/// ```typescript
/// openBrackets(text: string): number
/// ```
pub fn open_brackets(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "openBrackets")
}

/// ```typescript
/// stringValue(value: string | undefined): string | undefined
/// ```
pub fn string_value(_value_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stringValue")
}

/// ```typescript
/// openMultiline(reader: Reader, value: string): void
/// ```
pub fn open_multiline(_reader_1: &serde_json::Value, _value_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "openMultiline")
}

/// ```typescript
/// readHeader(reader: Reader, text: string, number: number): boolean
/// ```
pub fn read_header(
    _reader_1: &serde_json::Value,
    _text_2: &str,
    _number_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readHeader")
}

/// ```typescript
/// readKeyValue(reader: Reader, text: string, number: number): boolean
/// ```
pub fn read_key_value(
    _reader_1: &serde_json::Value,
    _text_2: &str,
    _number_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readKeyValue")
}

/// ```typescript
/// readLine(reader: Reader, raw: string, number: number): boolean
/// ```
pub fn read_line(
    _reader_1: &serde_json::Value,
    _raw_2: &str,
    _number_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readLine")
}

/// ```typescript
/// readTomlLines(contents: string): TomlLine[] | undefined
/// ```
pub fn read_toml_lines(_contents_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "readTomlLines")
}

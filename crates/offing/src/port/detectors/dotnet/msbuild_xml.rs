//! Scaffold for `src/detectors/dotnet/msbuild-xml.ts`.

const SOURCE: &str = "src/detectors/dotnet/msbuild-xml.ts";

/// ```typescript
/// fail(): never
/// ```
pub fn fail() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fail")
}

/// ```typescript
/// groupText(match: RegExpExecArray, index: number): string
/// ```
pub fn group_text(_ts_match_1: &serde_json::Value, _index_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "groupText")
}

/// ```typescript
/// leadingWhitespace(text: string, start: number): number
/// ```
pub fn leading_whitespace(_text_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "leadingWhitespace")
}

/// ```typescript
/// decode(text: string): string
/// ```
pub fn decode(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "decode")
}

/// ```typescript
/// callback_54_5(_all, name: keyof typeof predefinedEntities)
/// ```
pub fn decode_callback_54_5(
    _all_1: &serde_json::Value,
    _name_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_5")
}

/// ```typescript
/// leadingNewlines(value: string, end: number): number
/// ```
pub fn leading_newlines(_value_1: &str, _end_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "leadingNewlines")
}

/// ```typescript
/// new(private readonly text: string)
/// ```
pub fn xml_reader_new(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// read(): XmlElement | undefined
/// ```
pub fn xml_reader_read() -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// scan(): void
/// ```
pub fn xml_reader_scan() -> crate::StubResult<()> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// readMarkup(): void
/// ```
pub fn xml_reader_read_markup() -> crate::StubResult<()> {
    crate::stub(SOURCE, "readMarkup")
}

/// ```typescript
/// readCdata(): void
/// ```
pub fn xml_reader_read_cdata() -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCdata")
}

/// ```typescript
/// readEndTag(): void
/// ```
pub fn xml_reader_read_end_tag() -> crate::StubResult<()> {
    crate::stub(SOURCE, "readEndTag")
}

/// ```typescript
/// readStartTag(): void
/// ```
pub fn xml_reader_read_start_tag() -> crate::StubResult<()> {
    crate::stub(SOURCE, "readStartTag")
}

/// ```typescript
/// readAttributes(element: XmlElement): boolean
/// ```
pub fn xml_reader_read_attributes(_element_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readAttributes")
}

/// ```typescript
/// readAttribute(element: XmlElement): void
/// ```
pub fn xml_reader_read_attribute(_element_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readAttribute")
}

/// ```typescript
/// attach(element: XmlElement, selfClosing: boolean): void
/// ```
pub fn xml_reader_attach(
    _element_1: &serde_json::Value,
    _self_closing_2: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "attach")
}

/// ```typescript
/// depth(element: XmlElement): number
/// ```
pub fn xml_reader_depth(_element_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "depth")
}

/// ```typescript
/// advance(to: number): void
/// ```
pub fn xml_reader_advance(_to_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "advance")
}

/// ```typescript
/// closing(marker: string): number
/// ```
pub fn xml_reader_closing(_marker_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "closing")
}

/// ```typescript
/// addText(value: string): void
/// ```
pub fn xml_reader_add_text(_value_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addText")
}

/// ```typescript
/// readXml(contents: string): XmlElement | undefined
/// ```
pub fn read_xml(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readXml")
}

/// ```typescript
/// walk(element: XmlElement): Generator<XmlElement>
/// ```
pub fn walk(_element_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "walk")
}

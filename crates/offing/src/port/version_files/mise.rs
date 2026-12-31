//! Scaffold for `src/version-files/mise.ts`.

const SOURCE: &str = "src/version-files/mise.ts";

/// ```typescript
/// versionOf(value: unknown): string | undefined
/// ```
pub fn version_of(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "versionOf")
}

/// ```typescript
/// pinsForTool(raw: unknown, tool: string, line: number): MisePin[]
/// ```
pub fn pins_for_tool(
    _raw_1: &serde_json::Value,
    _tool_2: &str,
    _line_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pinsForTool")
}

/// ```typescript
/// callback_43_53(item)
/// ```
pub fn pins_for_tool_callback_43_53(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_53")
}

/// ```typescript
/// parseMisePins(contents: string): MisePin[]
/// ```
pub fn parse_mise_pins(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseMisePins")
}

/// ```typescript
/// noVersionData(path: string, line: number, component: string, reference: string): DetectorUnclassifiedReference
/// ```
pub fn no_version_data(
    _path_1: &str,
    _line_2: f64,
    _component_3: &str,
    _reference_4: &str,
) -> crate::StubResult<crate::types::DetectorUnclassifiedReference> {
    crate::stub(SOURCE, "noVersionData")
}

/// ```typescript
/// miseDeclarations<T>(path: string, contents: string, parsers: ReadonlyMap<string, (pin: MisePin) => T[]>, unclassified: DetectorUnclassifiedReference[]): T[]
/// ```
pub fn mise_declarations(
    _path_1: &str,
    _contents_2: &str,
    _parsers_3: &serde_json::Value,
    _unclassified_4: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "miseDeclarations")
}

/// ```typescript
/// callback_91_42(pin)
/// ```
pub fn mise_declarations_callback_91_42(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_42")
}

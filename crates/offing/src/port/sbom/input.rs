//! Scaffold for `src/sbom/input.ts`.

const SOURCE: &str = "src/sbom/input.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn cyclone_dx_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// new(message: string)
/// ```
pub fn spdx_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// object(value: unknown): value is JsonObject
/// ```
pub fn object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// atPointer(input: unknown, pointer: string): JsonObject
/// ```
pub fn at_pointer(
    _input_1: &serde_json::Value,
    _pointer_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "atPointer")
}

/// ```typescript
/// validateStrings(owner: JsonObject, fields: string[], pointer: string): void
/// ```
pub fn validate_strings(
    _owner_1: &serde_json::Value,
    _fields_2: &[String],
    _pointer_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateStrings")
}

/// ```typescript
/// spdx2References(component: SbomComponent, owner: JsonObject): SbomComponent[]
/// ```
pub fn spdx2_references(
    _component_1: &serde_json::Value,
    _owner_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "spdx2References")
}

/// ```typescript
/// callback_67_23(ref, index)
/// ```
pub fn spdx2_references_callback_67_23(
    _ts_ref_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_23")
}

/// ```typescript
/// validateCycloneDx(input: JsonObject): void
/// ```
pub fn validate_cyclone_dx(_input_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateCycloneDx")
}

/// ```typescript
/// checkComponent(component: SbomComponent, owner: JsonObject, format: SbomFamily, options: ScanInputOptions): Promise<SbomComponentCheck>
/// ```
pub fn check_component(
    _component_1: &serde_json::Value,
    _owner_2: &serde_json::Value,
    _format_3: &serde_json::Value,
    _options_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkComponent")
}

/// ```typescript
/// componentLocation(component: SbomComponent, format: SbomFamily): string
/// ```
pub fn component_location(
    _component_1: &serde_json::Value,
    _format_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "componentLocation")
}

/// ```typescript
/// scanEbb(input: unknown, options: ScanInputOptions, expected: "cyclonedx" | "spdx")
/// ```
pub fn scan_ebb(
    _input_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _expected_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanEbb")
}

/// ```typescript
/// callback_126_53(a, b)
/// ```
pub fn scan_ebb_callback_126_53(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_53")
}

/// ```typescript
/// callback_132_40({ purl })
/// ```
pub fn scan_ebb_callback_132_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_40")
}

/// ```typescript
/// missingPurl(component: Pick<SbomComponent, "name" | "pointer">, options: ScanInputOptions, pointer = component.pointer): void
/// ```
pub fn missing_purl(
    _component_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _pointer_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "missingPurl")
}

/// ```typescript
/// scanCycloneDx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_cyclone_dx(
    _input_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanCycloneDx")
}

/// ```typescript
/// scanSpdx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_spdx(
    _input_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanSpdx")
}

/// ```typescript
/// readFileInput(path: string, format: "CycloneDX BOM" | "SPDX document"): Promise<unknown>
/// ```
pub fn read_file_input(_path_1: &str, _format_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readFileInput")
}

/// ```typescript
/// scanCycloneDxFile(path: string): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_cyclone_dx_file(_path_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanCycloneDxFile")
}

/// ```typescript
/// scanSpdxFile(path: string): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_spdx_file(_path_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanSpdxFile")
}

/// ```typescript
/// scanSbomInput(input: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_sbom_input(
    _input_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanSbomInput")
}

/// ```typescript
/// scanSyft(artifacts: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_syft(
    _artifacts_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanSyft")
}

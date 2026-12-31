//! Scaffold for `src/sbom-scan.ts`.

const SOURCE: &str = "src/sbom-scan.ts";

/// ```typescript
/// findingsFor(path: string, component: SbomComponentCheck): Finding[]
/// ```
pub fn findings_for(
    _path_1: &str,
    _component_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "findingsFor")
}

/// ```typescript
/// callback_22_33({ ruleId, title, summary, severity, sources, deadline, replacement, migration })
/// ```
pub fn findings_for_callback_22_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_33")
}

/// ```typescript
/// scanSbom(input: unknown, root: string, path: string): Promise<ScanResult>
/// ```
pub fn scan_sbom(
    _input_1: &serde_json::Value,
    _root_2: &str,
    _path_3: &str,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanSbom")
}

/// ```typescript
/// onMissingPurl(component, jsonPointer)
/// ```
pub fn scan_sbom_on_missing_purl(
    _component_1: &serde_json::Value,
    _json_pointer_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onMissingPurl")
}

/// ```typescript
/// callback_63_7({ component, reference })
/// ```
pub fn scan_sbom_callback_63_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_7")
}

/// ```typescript
/// readInput(stream: AsyncIterable<Buffer>): Promise<unknown>
/// ```
pub fn read_input(_stream_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readInput")
}

/// ```typescript
/// outsideRoot(relative: string): boolean
/// ```
pub fn outside_root(_relative_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "outsideRoot")
}

/// ```typescript
/// readSbomDocument(file: string, root = process.cwd(), workspaceOnly = false): Promise<unknown>
/// ```
pub fn read_sbom_document(
    _file_1: &str,
    _root_2: Option<&serde_json::Value>,
    _workspace_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readSbomDocument")
}

/// ```typescript
/// scanSbomFile(file: string, root = process.cwd(), workspaceOnly = false): Promise<ScanResult>
/// ```
pub fn scan_sbom_file(
    _file_1: &str,
    _root_2: Option<&serde_json::Value>,
    _workspace_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanSbomFile")
}

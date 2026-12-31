//! Scaffold for `src/fleet/archive.ts`.

const SOURCE: &str = "src/fleet/archive.ts";

/// ```typescript
/// archiveBytes(response: Response): Promise<Buffer>
/// ```
pub fn archive_bytes(_response_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "archiveBytes")
}

/// ```typescript
/// callback_28_33()
/// ```
pub fn archive_bytes_callback_28_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_33")
}

/// ```typescript
/// field(header: Buffer, offset: number, length: number): string
/// ```
pub fn field(
    _header_1: &serde_json::Value,
    _offset_2: f64,
    _length_3: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "field")
}

/// ```typescript
/// paxPath(body: Buffer): string | undefined
/// ```
pub fn pax_path(_body_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "paxPath")
}

/// ```typescript
/// writeInputs(tar: Buffer, directory: string, selection: FleetSelection): Promise<void>
/// ```
pub fn write_inputs(
    _tar_1: &serde_json::Value,
    _directory_2: &str,
    _selection_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeInputs")
}

/// ```typescript
/// fetchArchiveTree(response: Response, directory: string, selection: FleetSelection): Promise<number>
/// ```
pub fn fetch_archive_tree(
    _response_1: &serde_json::Value,
    _directory_2: &str,
    _selection_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fetchArchiveTree")
}

/// ```typescript
/// callback_93_90()
/// ```
pub fn fetch_archive_tree_callback_93_90() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_90")
}

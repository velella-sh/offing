//! Scaffold for `src/detectors/container/rpmdb.ts`.

const SOURCE: &str = "src/detectors/container/rpmdb.ts";

/// ```typescript
/// varint(page: Buffer, at: number): [value: number, next: number]
/// ```
pub fn varint(_page_1: &serde_json::Value, _at_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "varint")
}

/// ```typescript
/// page(database: Database, number: number): Buffer
/// ```
pub fn page(
    _database_1: &serde_json::Value,
    _number_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "page")
}

/// ```typescript
/// payload(database: Database, leaf: Buffer, at: number): Buffer | undefined
/// ```
pub fn payload(
    _database_1: &serde_json::Value,
    _leaf_2: &serde_json::Value,
    _at_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "payload")
}

/// ```typescript
/// columns(record: Buffer): Array<{ type: number; bytes: Buffer }>
/// ```
pub fn columns(_record_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "columns")
}

/// ```typescript
/// rows(database: Database, root: number): Buffer[]
/// ```
pub fn rows(
    _database_1: &serde_json::Value,
    _root_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rows")
}

/// ```typescript
/// headerPackage(blob: Buffer): RpmPackage | undefined
/// ```
pub fn header_package(_blob_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "headerPackage")
}

/// ```typescript
/// parseRpmDatabase(data: Buffer): RpmPackage[]
/// ```
pub fn parse_rpm_database(
    _data_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseRpmDatabase")
}

/// ```typescript
/// callback_141_13(row)
/// ```
pub fn parse_rpm_database_callback_141_13(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_13")
}

/// ```typescript
/// callback_144_80(record)
/// ```
pub fn parse_rpm_database_callback_144_80(
    _record_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_80")
}

/// ```typescript
/// callback_145_41({ type })
/// ```
pub fn parse_rpm_database_callback_144_80_callback_145_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_41")
}

//! Scaffold for `src/detectors/container/package-database.ts`.

const SOURCE: &str = "src/detectors/container/package-database.ts";

/// ```typescript
/// parseBlocks(text: string, nameKey: string, versionKey: string, archKey: string): Parsed[]
/// ```
pub fn parse_blocks(
    _text_1: &str,
    _name_key_2: &str,
    _version_key_3: &str,
    _arch_key_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseBlocks")
}

/// ```typescript
/// dpkg(data: Buffer): Parsed[]
/// ```
pub fn dpkg(_data_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dpkg")
}

/// ```typescript
/// apk(data: Buffer): Parsed[]
/// ```
pub fn apk(_data_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "apk")
}

/// ```typescript
/// callback_72_28()
/// ```
pub fn callback_72_28() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_28")
}

/// ```typescript
/// callback_73_31()
/// ```
pub fn callback_73_31() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_31")
}

/// ```typescript
/// readPackageDatabase(source: PackageSource): Promise<{ packages?: RootfsPackageDatabase }>
/// ```
pub fn read_package_database(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readPackageDatabase")
}

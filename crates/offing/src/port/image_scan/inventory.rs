//! Scaffold for `src/image-scan/inventory.ts`.

const SOURCE: &str = "src/image-scan/inventory.ts";

/// ```typescript
/// object(value: unknown): value is Record<string, unknown>
/// ```
pub fn object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// evidenceFile(path: string): boolean
/// ```
pub fn evidence_file(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "evidenceFile")
}

/// ```typescript
/// field(text: string, prefix: string): string | undefined
/// ```
pub fn field(_text_1: &str, _prefix_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "field")
}

/// ```typescript
/// callback_29_11(line)
/// ```
pub fn field_callback_29_11(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_11")
}

/// ```typescript
/// observation(kind: Observation["kind"], purl: string, version: unknown, path: string, line = 1): Observation[]
/// ```
pub fn observation(
    _kind_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: &serde_json::Value,
    _path_4: &str,
    _line_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "observation")
}

/// ```typescript
/// operatingSystem(files: Map<string, string>): Observation[]
/// ```
pub fn operating_system(_files_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "operatingSystem")
}

/// ```typescript
/// callback_40_32(name)
/// ```
pub fn operating_system_callback_40_32(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_32")
}

/// ```typescript
/// runtimes(config: Record<string, unknown>, files: Map<string, string>): Observation[]
/// ```
pub fn runtimes(
    _config_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimes")
}

/// ```typescript
/// callback_58_29(value: unknown, index: number)
/// ```
pub fn runtimes_callback_58_29(
    _value_1: &serde_json::Value,
    _index_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_29")
}

/// ```typescript
/// callback_63_27({ env: key, purl, binary })
/// ```
pub fn runtimes_callback_63_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_27")
}

/// ```typescript
/// callback_66_79(file)
/// ```
pub fn runtimes_callback_63_27_callback_66_79(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_79")
}

/// ```typescript
/// callback_68_99(item)
/// ```
pub fn runtimes_callback_63_27_callback_68_99(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_99")
}

/// ```typescript
/// npmPackage(path: string, contents: string): Observation[]
/// ```
pub fn npm_package(_path_1: &str, _contents_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "npmPackage")
}

/// ```typescript
/// callback_81_106(item)
/// ```
pub fn npm_package_callback_81_106(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_106")
}

/// ```typescript
/// pythonPackage(path: string, contents: string): Observation[]
/// ```
pub fn python_package(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonPackage")
}

/// ```typescript
/// callback_94_49(record)
/// ```
pub fn python_package_callback_94_49(
    _record_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_49")
}

/// ```typescript
/// nativeRuntime(name: string, version: string, path: string, line: number): Observation[]
/// ```
pub fn native_runtime(
    _name_1: &str,
    _version_2: &str,
    _path_3: &str,
    _line_4: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nativeRuntime")
}

/// ```typescript
/// nativePackages(path: string, contents: string, dpkg: boolean, distro: string | undefined): Observation[]
/// ```
pub fn native_packages(
    _path_1: &str,
    _contents_2: &str,
    _dpkg_3: bool,
    _distro_4: Option<&str>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nativePackages")
}

/// ```typescript
/// inventory(config: Record<string, unknown>, files: Map<string, string>): Observation[]
/// ```
pub fn inventory(
    _config_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "inventory")
}

/// ```typescript
/// callback_140_5(a, b)
/// ```
pub fn inventory_callback_140_5(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_5")
}

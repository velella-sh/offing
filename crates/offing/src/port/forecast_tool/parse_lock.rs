//! Scaffold for `src/forecast-tool/parse-lock.ts`.

const SOURCE: &str = "src/forecast-tool/parse-lock.ts";

/// ```typescript
/// lockReferences(packages: Record<string, unknown>, path: string): Reference[]
/// ```
pub fn lock_references(
    _packages_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lockReferences")
}

/// ```typescript
/// legacyLockReferences(contents: string, path: string): Reference[]
/// ```
pub fn legacy_lock_references(
    _contents_1: &str,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "legacyLockReferences")
}

/// ```typescript
/// callback_29_37([name, versions])
/// ```
pub fn legacy_lock_references_callback_29_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_37")
}

/// ```typescript
/// callback_30_44(version)
/// ```
pub fn legacy_lock_references_callback_29_37_callback_30_44(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_44")
}

/// ```typescript
/// manifestReferences(contents: string, path: string): Reference[]
/// ```
pub fn manifest_references(
    _contents_1: &str,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifestReferences")
}

/// ```typescript
/// onObjectProperty(name, _offset, _length, line, _column, pathSupplier)
/// ```
pub fn manifest_references_on_object_property(
    _name_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
    _length_3: &serde_json::Value,
    _line_4: &serde_json::Value,
    _column_5: &serde_json::Value,
    _path_supplier_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onObjectProperty")
}

/// ```typescript
/// readLockfile(contents: string, lock: Record<string, unknown>, path: string): Reference[]
/// ```
pub fn read_lockfile(
    _contents_1: &str,
    _lock_2: &serde_json::Value,
    _path_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readLockfile")
}

/// ```typescript
/// parseNpm(contents: string, path?: string): Reference[]
/// ```
pub fn parse_npm(
    _contents_1: &str,
    _path_2: Option<&str>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseNpm")
}

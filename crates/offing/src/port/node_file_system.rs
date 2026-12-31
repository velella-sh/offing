//! Scaffold for `src/node-file-system.ts`.

const SOURCE: &str = "src/node-file-system.ts";

/// ```typescript
/// readDirectory(path)
/// ```
pub fn read_directory(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDirectory")
}

/// ```typescript
/// readBytes(path)
/// ```
pub fn read_bytes(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBytes")
}

/// ```typescript
/// readText(path)
/// ```
pub fn read_text(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// size(path)
/// ```
pub fn size(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "size")
}

/// ```typescript
/// stat(path)
/// ```
pub fn stat(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stat")
}

/// ```typescript
/// exists(path)
/// ```
pub fn exists(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// callback_20_7()
/// ```
pub fn exists_callback_20_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_7")
}

/// ```typescript
/// callback_21_7()
/// ```
pub fn exists_callback_21_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_7")
}

/// ```typescript
/// writeText(path, content)
/// ```
pub fn write_text(
    _path_1: &serde_json::Value,
    _content_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeText")
}

/// ```typescript
/// writeTextAtomically(path, content)
/// ```
pub fn write_text_atomically(
    _path_1: &serde_json::Value,
    _content_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeTextAtomically")
}

/// ```typescript
/// copy(from, to)
/// ```
pub fn copy(
    _from_1: &serde_json::Value,
    _to_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "copy")
}

/// ```typescript
/// makeTemporaryDirectory(prefix)
/// ```
pub fn make_temporary_directory(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makeTemporaryDirectory")
}

/// ```typescript
/// remove(path)
/// ```
pub fn remove(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remove")
}

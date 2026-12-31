//! Scaffold for `src/usage/dynamic-references.ts`.

const SOURCE: &str = "src/usage/dynamic-references.ts";

/// ```typescript
/// findRubyDynamicReferences(root: string, fileSystem: ScanFileSystem = nodeFileSystem): Promise<RubyDynamicReference[]>
/// ```
pub fn find_ruby_dynamic_references(
    _root_1: &str,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findRubyDynamicReferences")
}

/// ```typescript
/// include(language)
/// ```
pub fn find_ruby_dynamic_references_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_64_5(left, right)
/// ```
pub fn find_ruby_dynamic_references_callback_64_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_5")
}

/// ```typescript
/// findPhpDynamicReferences(root: string, fileSystem: ScanFileSystem = nodeFileSystem): Promise<PhpDynamicReference[]>
/// ```
pub fn find_php_dynamic_references(
    _root_1: &str,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findPhpDynamicReferences")
}

/// ```typescript
/// include(language)
/// ```
pub fn find_php_dynamic_references_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// uniquePhpDynamicReferences(found: readonly PhpDynamicReference[]): PhpDynamicReference[]
/// ```
pub fn unique_php_dynamic_references(
    _found_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "uniquePhpDynamicReferences")
}

/// ```typescript
/// callback_141_5(left, right)
/// ```
pub fn unique_php_dynamic_references_callback_141_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_5")
}

/// ```typescript
/// findDartDynamicReferences(root: string, fileSystem: ScanFileSystem = nodeFileSystem): Promise<DartDynamicReference[]>
/// ```
pub fn find_dart_dynamic_references(
    _root_1: &str,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findDartDynamicReferences")
}

/// ```typescript
/// include(language)
/// ```
pub fn find_dart_dynamic_references_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_178_7(line, index)
/// ```
pub fn find_dart_dynamic_references_callback_178_7(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_7")
}

/// ```typescript
/// callback_197_5(left, right)
/// ```
pub fn find_dart_dynamic_references_callback_197_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_197_5")
}

/// ```typescript
/// findSwiftDynamicReferences(root: string, fileSystem: ScanFileSystem = nodeFileSystem): Promise<SwiftDynamicReference[]>
/// ```
pub fn find_swift_dynamic_references(
    _root_1: &str,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findSwiftDynamicReferences")
}

/// ```typescript
/// include(language)
/// ```
pub fn find_swift_dynamic_references_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_244_5(left, right)
/// ```
pub fn find_swift_dynamic_references_callback_244_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_244_5")
}

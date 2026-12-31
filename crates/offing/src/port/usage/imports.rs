//! Scaffold for `src/usage/imports.ts`.

const SOURCE: &str = "src/usage/imports.ts";

/// ```typescript
/// javascriptBindings(clause: string, module: string): Binding[]
/// ```
pub fn javascript_bindings(
    _clause_1: &str,
    _module_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "javascriptBindings")
}

/// ```typescript
/// pythonImports(line: string, lineNumber: number): ImportReference[]
/// ```
pub fn python_imports(
    _line_1: &str,
    _line_number_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonImports")
}

/// ```typescript
/// callback_52_47(entry): Binding[]
/// ```
pub fn python_imports_callback_52_47(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_52_47")
}

/// ```typescript
/// swiftImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn swift_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "swiftImports")
}

/// ```typescript
/// swiftAliases(maskedLines: readonly string[]): SwiftAlias[]
/// ```
pub fn swift_aliases(_masked_lines_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "swiftAliases")
}

/// ```typescript
/// csharpImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn csharp_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "csharpImports")
}

/// ```typescript
/// goPackageName(path: string): string
/// ```
pub fn go_package_name(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "goPackageName")
}

/// ```typescript
/// goImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn go_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goImports")
}

/// ```typescript
/// jvmImports(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn jvm_imports(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jvmImports")
}

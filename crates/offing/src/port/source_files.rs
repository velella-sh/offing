//! Scaffold for `src/source-files.ts`.

const SOURCE: &str = "src/source-files.ts";

/// ```typescript
/// languageFor(path: string): SourceLanguage | undefined
/// ```
pub fn language_for(_path_1: &str) -> crate::StubResult<Option<crate::types::SourceLanguage>> {
    crate::stub(SOURCE, "languageFor")
}

/// ```typescript
/// sourceFileEntries(root: string, wanted: SourceFileWalk, fileSystem: ScanFileSystem = nodeFileSystem): AsyncGenerator<SourceFile>
/// ```
pub fn source_file_entries(
    _root_1: &str,
    _wanted_2: &serde_json::Value,
    _file_system_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sourceFileEntries")
}

/// ```typescript
/// descend(directory: string, prefix: string): AsyncGenerator<SourceFile>
/// ```
pub fn source_file_entries_descend(
    _directory_1: &str,
    _prefix_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "descend")
}

/// ```typescript
/// sourceFiles(root: string, wanted: SourceFileWalk, fileSystem: ScanFileSystem = nodeFileSystem): Promise<SourceFile[]>
/// ```
pub fn source_files(
    _root_1: &str,
    _wanted_2: &serde_json::Value,
    _file_system_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sourceFiles")
}

/// ```typescript
/// hasSourceFiles(root: string, language: SourceLanguage, fileSystem: ScanFileSystem = nodeFileSystem): Promise<boolean>
/// ```
pub fn has_source_files(
    _root_1: &str,
    _language_2: &crate::types::SourceLanguage,
    _file_system_3: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasSourceFiles")
}

/// ```typescript
/// include(candidate)
/// ```
pub fn has_source_files_include(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

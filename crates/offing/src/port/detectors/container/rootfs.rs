//! Scaffold for `src/detectors/container/rootfs.ts`.

const SOURCE: &str = "src/detectors/container/rootfs.ts";

/// ```typescript
/// insideRoot(root: string, target: string): boolean
/// ```
pub fn inside_root(_root_1: &str, _target_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "insideRoot")
}

/// ```typescript
/// readContained(root: string, entry: string, limit: number): Promise<Buffer | undefined>
/// ```
pub fn read_contained(
    _root_1: &str,
    _entry_2: &str,
    _limit_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readContained")
}

/// ```typescript
/// directorySource(root: string): RootfsSource
/// ```
pub fn directory_source(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "directorySource")
}

/// ```typescript
/// path(entry)
/// ```
pub fn directory_source_path(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "path")
}

/// ```typescript
/// read(entry)
/// ```
pub fn directory_source_read(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// bytes(entry)
/// ```
pub fn directory_source_bytes(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bytes")
}

/// ```typescript
/// list(directory)
/// ```
pub fn directory_source_list(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_104_29(left, right)
/// ```
pub fn directory_source_list_callback_104_29(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_29")
}

/// ```typescript
/// callback_104_87(entry)
/// ```
pub fn directory_source_list_callback_104_87(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_87")
}

/// ```typescript
/// archiveSource(label: string, entries: ReadonlyMap<string, ArchiveEntry>): RootfsSource
/// ```
pub fn archive_source(
    _label_1: &str,
    _entries_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "archiveSource")
}

/// ```typescript
/// path(entry)
/// ```
pub fn archive_source_path(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "path")
}

/// ```typescript
/// read(entry)
/// ```
pub fn archive_source_read(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// bytes(entry)
/// ```
pub fn archive_source_bytes(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bytes")
}

/// ```typescript
/// list(directory)
/// ```
pub fn archive_source_list(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_134_46(left, right)
/// ```
pub fn archive_source_list_callback_134_46(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_46")
}

/// ```typescript
/// readRootfs(source: string): Promise<RootfsSnapshot | undefined>
/// ```
pub fn read_rootfs(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readRootfs")
}

/// ```typescript
/// findRootfsSnapshots(root: string): Promise<RootfsSnapshot[]>
/// ```
pub fn find_rootfs_snapshots(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findRootfsSnapshots")
}

/// ```typescript
/// callback_175_13(entry)
/// ```
pub fn find_rootfs_snapshots_callback_175_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_13")
}

/// ```typescript
/// callback_176_10(entry)
/// ```
pub fn find_rootfs_snapshots_callback_176_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_10")
}

/// ```typescript
/// callback_177_11(left, right)
/// ```
pub fn find_rootfs_snapshots_callback_177_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_177_11")
}

/// ```typescript
/// snapshot(source: RootfsSource): Promise<RootfsSnapshot | undefined>
/// ```
pub fn snapshot(_source_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "snapshot")
}

/// ```typescript
/// osReleaseLine(raw: string): { key: string; value: string } | undefined
/// ```
pub fn os_release_line(_raw_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "osReleaseLine")
}

/// ```typescript
/// parseOsRelease(contents: string): Omit<RootfsOsRelease, "entry" | "path"> | undefined
/// ```
pub fn parse_os_release(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseOsRelease")
}

/// ```typescript
/// lineOf(contents: string, match: RegExpExecArray): number
/// ```
pub fn line_of(_contents_1: &str, _ts_match_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// parseNodeVersionHeader(contents: string): { version: string; line: number } | undefined
/// ```
pub fn parse_node_version_header(
    _contents_1: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseNodeVersionHeader")
}

/// ```typescript
/// parseGoVersion(contents: string): { version: string; line: number } | undefined
/// ```
pub fn parse_go_version(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseGoVersion")
}

/// ```typescript
/// parseJavaRelease(contents: string): { version: string; line: number } | undefined
/// ```
pub fn parse_java_release(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseJavaRelease")
}

/// ```typescript
/// pythonVersion(name: string): string | undefined
/// ```
pub fn python_version(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pythonVersion")
}

/// ```typescript
/// rubyVersion(name: string): string | undefined
/// ```
pub fn ruby_version(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rubyVersion")
}

/// ```typescript
/// majorMinor(version: string): string
/// ```
pub fn major_minor(_version_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "majorMinor")
}

/// ```typescript
/// phpVersion(name: string): string | undefined
/// ```
pub fn php_version(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "phpVersion")
}

/// ```typescript
/// dotnetVersion(name: string): string | undefined
/// ```
pub fn dotnet_version(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dotnetVersion")
}

/// ```typescript
/// names(source: RootfsSource, directory: string): Promise<string[]>
/// ```
pub fn names(_source_1: &serde_json::Value, _directory_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "names")
}

/// ```typescript
/// collectNode(source: RootfsSource, add: AddEvidence): Promise<void>
/// ```
pub fn collect_node(
    _source_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectNode")
}

/// ```typescript
/// collectGo(source: RootfsSource, add: AddEvidence): Promise<void>
/// ```
pub fn collect_go(
    _source_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectGo")
}

/// ```typescript
/// collectJava(source: RootfsSource, add: AddEvidence): Promise<void>
/// ```
pub fn collect_java(
    _source_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectJava")
}

/// ```typescript
/// callback_334_42(left, right)
/// ```
pub fn collect_java_callback_334_42(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_42")
}

/// ```typescript
/// collectNamed(source: RootfsSource, directories: readonly string[], runtime: Runtime, versionOf: (name: string) => string | undefined, identityOf: (version: string) => string, add: AddEvidence): Promise<void>
/// ```
pub fn collect_named(
    _source_1: &serde_json::Value,
    _directories_2: &[String],
    _runtime_3: &serde_json::Value,
    _version_of_4: &serde_json::Value,
    _identity_of_5: &serde_json::Value,
    _add_6: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectNamed")
}

/// ```typescript
/// collectBinaries(source: RootfsSource, add: AddEvidence): Promise<void>
/// ```
pub fn collect_binaries(
    _source_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectBinaries")
}

/// ```typescript
/// identity(version: string): string
/// ```
pub fn identity(_version_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identity")
}

/// ```typescript
/// runtimeEvidence(source: RootfsSource): Promise<RootfsRuntimeEvidence[]>
/// ```
pub fn runtime_evidence(
    _source_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimeEvidence")
}

/// ```typescript
/// add(runtime, version, entry, line, identityKey = version)
/// ```
pub fn runtime_evidence_add(
    _runtime_1: &serde_json::Value,
    _version_2: &serde_json::Value,
    _entry_3: &serde_json::Value,
    _line_4: &serde_json::Value,
    _identity_key_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// callback_399_5(left, right)
/// ```
pub fn runtime_evidence_callback_399_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_399_5")
}

/// ```typescript
/// field(block: Buffer, start: number, length: number): string
/// ```
pub fn field(
    _block_1: &serde_json::Value,
    _start_2: f64,
    _length_3: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "field")
}

/// ```typescript
/// octal(block: Buffer, start: number, length: number): number
/// ```
pub fn octal(
    _block_1: &serde_json::Value,
    _start_2: f64,
    _length_3: f64,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "octal")
}

/// ```typescript
/// entryName(block: Buffer): string
/// ```
pub fn entry_name(_block_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "entryName")
}

/// ```typescript
/// emptyBlock(block: Buffer): boolean
/// ```
pub fn empty_block(_block_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "emptyBlock")
}

/// ```typescript
/// normalizeArchiveEntries(entries: ReadonlyMap<string, ArchiveEntry>): Map<string, ArchiveEntry>
/// ```
pub fn normalize_archive_entries(
    _entries_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "normalizeArchiveEntries")
}

/// ```typescript
/// keptBytes(name: string): number
/// ```
pub fn kept_bytes(_name_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "keptBytes")
}

/// ```typescript
/// entryType(flag: string): ArchiveEntry["type"]
/// ```
pub fn entry_type(_flag_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "entryType")
}

/// ```typescript
/// push(chunk: Uint8Array): void
/// ```
pub fn tar_reader_push(_chunk_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "push")
}

/// ```typescript
/// step(): boolean
/// ```
pub fn tar_reader_step() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "step")
}

/// ```typescript
/// skipPadding(): boolean
/// ```
pub fn tar_reader_skip_padding() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipPadding")
}

/// ```typescript
/// readBody(): boolean
/// ```
pub fn tar_reader_read_body() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readBody")
}

/// ```typescript
/// readHeader(): boolean
/// ```
pub fn tar_reader_read_header() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readHeader")
}

/// ```typescript
/// finish(): void
/// ```
pub fn tar_reader_finish() -> crate::StubResult<()> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// readArchive(path: string): Promise<Map<string, ArchiveEntry> | undefined>
/// ```
pub fn read_archive(_path_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readArchive")
}

/// ```typescript
/// callback_563_25(error)
/// ```
pub fn read_archive_callback_563_25(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_563_25")
}

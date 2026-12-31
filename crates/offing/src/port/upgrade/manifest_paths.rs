//! Scaffold for `src/upgrade/manifest-paths.ts`.

const SOURCE: &str = "src/upgrade/manifest-paths.ts";

/// ```typescript
/// readRecord(root: string, path: string, parse: (text: string) => unknown): Promise<RecordValue>
/// ```
pub fn read_record(
    _root_1: &str,
    _path_2: &str,
    _parse_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRecord")
}

/// ```typescript
/// normalizePython(name: string): string
/// ```
pub fn normalize_python(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizePython")
}

/// ```typescript
/// pythonDependency(value: unknown): Dependency[]
/// ```
pub fn python_dependency(
    _value_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonDependency")
}

/// ```typescript
/// pythonTable(value: unknown): Dependency[]
/// ```
pub fn python_table(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonTable")
}

/// ```typescript
/// callback_41_48([name, declaration])
/// ```
pub fn python_table_callback_41_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_48")
}

/// ```typescript
/// pythonDependencies(value: unknown): Dependency[]
/// ```
pub fn python_dependencies(
    _value_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonDependencies")
}

/// ```typescript
/// pythonRoots(manifest: RecordValue): Dependency[]
/// ```
pub fn python_roots(_manifest_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonRoots")
}

/// ```typescript
/// callback_64_72(value)
/// ```
pub fn python_roots_callback_64_72(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_72")
}

/// ```typescript
/// callback_67_69(value)
/// ```
pub fn python_roots_callback_67_69(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_69")
}

/// ```typescript
/// callback_70_23(group)
/// ```
pub fn python_roots_callback_70_23(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_23")
}

/// ```typescript
/// localUvPackage(entry: RecordValue): boolean
/// ```
pub fn local_uv_package(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "localUvPackage")
}

/// ```typescript
/// packageEntry(entry: RecordValue, dependencies: Dependency[]): Package[]
/// ```
pub fn package_entry(
    _entry_1: &serde_json::Value,
    _dependencies_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packageEntry")
}

/// ```typescript
/// makeGraph(packages: Package[], roots: Dependency[], normalize: (name: string) => string): LockedGraph
/// ```
pub fn make_graph(
    _packages_1: &[serde_json::Value],
    _roots_2: &[serde_json::Value],
    _normalize_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makeGraph")
}

/// ```typescript
/// resolve({ name, version }: Dependency): string[]
/// ```
pub fn make_graph_resolve(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "resolve")
}

/// ```typescript
/// callback_100_57(entry)
/// ```
pub fn make_graph_resolve_callback_100_57(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_57")
}

/// ```typescript
/// callback_107_33(entry)
/// ```
pub fn make_graph_callback_107_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_33")
}

/// ```typescript
/// pythonGraph(root: string, path: string): Promise<LockedGraph>
/// ```
pub fn python_graph(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pythonGraph")
}

/// ```typescript
/// callback_118_63(entry)
/// ```
pub fn python_graph_callback_118_63(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_63")
}

/// ```typescript
/// callback_120_13(entry)
/// ```
pub fn python_graph_callback_120_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_13")
}

/// ```typescript
/// callback_121_14(entry)
/// ```
pub fn python_graph_callback_121_14(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_14")
}

/// ```typescript
/// composerGraph(root: string): Promise<LockedGraph>
/// ```
pub fn composer_graph(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "composerGraph")
}

/// ```typescript
/// callback_130_68(name)
/// ```
pub fn composer_graph_callback_130_68(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_68")
}

/// ```typescript
/// callback_131_96(entry)
/// ```
pub fn composer_graph_callback_131_96(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_96")
}

/// ```typescript
/// callback_134_40(name)
/// ```
pub fn composer_graph_callback_131_96_callback_134_40(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_40")
}

/// ```typescript
/// callback_137_37(name)
/// ```
pub fn composer_graph_callback_137_37(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_37")
}

/// ```typescript
/// attachManifestChains(root: string, issues: UpgradeIssue[]): Promise<void>
/// ```
pub fn attach_manifest_chains(
    _root_1: &str,
    _issues_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "attachManifestChains")
}

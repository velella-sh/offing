//! Scaffold for `src/upgrade/pnpm-lock.ts`.

const SOURCE: &str = "src/upgrade/pnpm-lock.ts";

/// ```typescript
/// scalarValue(node: unknown): string | undefined
/// ```
pub fn scalar_value(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scalarValue")
}

/// ```typescript
/// mapValue(node: unknown, key: string): unknown
/// ```
pub fn map_value(
    _node_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mapValue")
}

/// ```typescript
/// callback_32_26(pair)
/// ```
pub fn map_value_callback_32_26(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_26")
}

/// ```typescript
/// truthy(node: unknown): boolean
/// ```
pub fn truthy(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "truthy")
}

/// ```typescript
/// enginesNode(value: unknown): { range: string; line: number } | undefined
/// ```
pub fn engines_node(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "enginesNode")
}

/// ```typescript
/// callback_42_36(pair)
/// ```
pub fn engines_node_callback_42_36(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_36")
}

/// ```typescript
/// callback_44_41(pair)
/// ```
pub fn engines_node_callback_44_41(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_41")
}

/// ```typescript
/// packageKey(raw: string | undefined): { name: string; version: string } | undefined
/// ```
pub fn package_key(_raw_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageKey")
}

/// ```typescript
/// keyOf(name: string, version: string): string
/// ```
pub fn key_of(_name_1: &str, _version_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "keyOf")
}

/// ```typescript
/// dependencyVersion(node: unknown): string | undefined
/// ```
pub fn dependency_version(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependencyVersion")
}

/// ```typescript
/// dependencyKey(name: string, raw: string): string | undefined
/// ```
pub fn dependency_key(_name_1: &str, _raw_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependencyKey")
}

/// ```typescript
/// collect(importer: unknown, sections: string[], into: Set<string>): void
/// ```
pub fn collect(
    _importer_1: &serde_json::Value,
    _sections_2: &[String],
    _into_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// importerRoots(root: unknown): { production: Set<string>; dev: Set<string> }
/// ```
pub fn importer_roots(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "importerRoots")
}

/// ```typescript
/// callback_104_57(pair)
/// ```
pub fn importer_roots_callback_104_57(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_57")
}

/// ```typescript
/// snapshotGraph(root: unknown): Map<string, string[]>
/// ```
pub fn snapshot_graph(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "snapshotGraph")
}

/// ```typescript
/// chainGraph(root: unknown): LockedGraph
/// ```
pub fn chain_graph(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "chainGraph")
}

/// ```typescript
/// callback_152_76(id)
/// ```
pub fn chain_graph_callback_152_76(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_76")
}

/// ```typescript
/// reachable(roots: Set<string>, graph: Map<string, string[]>): Set<string>
/// ```
pub fn reachable(
    _roots_1: &serde_json::Value,
    _graph_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reachable")
}

/// ```typescript
/// lockfileVersion(root: unknown): string | undefined
/// ```
pub fn lockfile_version(_root_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lockfileVersion")
}

/// ```typescript
/// supported(version: string): boolean
/// ```
pub fn supported(_version_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "supported")
}

/// ```typescript
/// lineLookup(text: string): (offset: number) => number
/// ```
pub fn line_lookup(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineLookup")
}

/// ```typescript
/// callback_183_10(offset: number): number
/// ```
pub fn line_lookup_callback_183_10(_offset_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "callback_183_10")
}

/// ```typescript
/// readLockfile(root: string): Promise<string | undefined>
/// ```
pub fn read_lockfile(_root_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readLockfile")
}

/// ```typescript
/// targetVersions(version: string): string[] | undefined
/// ```
pub fn target_versions(_version_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "targetVersions")
}

/// ```typescript
/// reachableFlags(root: unknown): Reachability
/// ```
pub fn reachable_flags(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reachableFlags")
}

/// ```typescript
/// entryDev(value: unknown, key: string, reach: Reachability | undefined): boolean
/// ```
pub fn entry_dev(
    _value_1: &serde_json::Value,
    _key_2: &str,
    _reach_3: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "entryDev")
}

/// ```typescript
/// packageEntries(items: readonly PackagePair[], line: (offset: number) => number, reach: Reachability | undefined, graph: LockedGraph): PackageEntry[]
/// ```
pub fn package_entries(
    _items_1: &[serde_json::Value],
    _line_2: &serde_json::Value,
    _reach_3: Option<&serde_json::Value>,
    _graph_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packageEntries")
}

/// ```typescript
/// readPackages(text: string): PackageEntry[]
/// ```
pub fn read_packages(_text_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readPackages")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_309_32(candidate)
/// ```
pub fn analyze_callback_309_32(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_32")
}

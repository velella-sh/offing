//! Scaffold for `src/upgrade/npm-lock.ts`.

const SOURCE: &str = "src/upgrade/npm-lock.ts";

/// ```typescript
/// truthy(value: JsonNode | undefined): boolean
/// ```
pub fn truthy(_value_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "truthy")
}

/// ```typescript
/// lockfileVersion(text: string): { version: number; line: number } | undefined
/// ```
pub fn lockfile_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lockfileVersion")
}

/// ```typescript
/// readText(root: string, name: string): Promise<string | undefined>
/// ```
pub fn read_text(_root_1: &str, _name_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// readLockfiles(root: string): Promise<Lockfile[]>
/// ```
pub fn read_lockfiles(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readLockfiles")
}

/// ```typescript
/// readPackages(text: string): LockPackage[]
/// ```
pub fn read_packages(_text_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readPackages")
}

/// ```typescript
/// targetVersions(version: string): string[] | undefined
/// ```
pub fn target_versions(_version_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "targetVersions")
}

/// ```typescript
/// identity(entry: LockPackage): string
/// ```
pub fn identity(_entry_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identity")
}

/// ```typescript
/// bestChains(entries: LockPackage[], chainFor: (path: string) => string[] | undefined): Map<string, string[]>
/// ```
pub fn best_chains(
    _entries_1: &[serde_json::Value],
    _chain_for_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bestChains")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// callback_129_7(lockfile)
/// ```
pub fn applies_callback_129_7(
    _lockfile_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_7")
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
/// callback_162_27(candidate)
/// ```
pub fn analyze_callback_162_27(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_27")
}

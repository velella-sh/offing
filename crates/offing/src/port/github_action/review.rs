//! Scaffold for `src/github-action/review.ts`.

const SOURCE: &str = "src/github-action/review.ts";

/// ```typescript
/// reviewRange(root: string, base: string, head: string): { base: string; head: string; range: string }
/// ```
pub fn review_range(
    _root_1: &str,
    _base_2: &str,
    _head_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewRange")
}

/// ```typescript
/// commit(ref: string)
/// ```
pub fn review_range_commit(_ts_ref_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commit")
}

/// ```typescript
/// committedText(root: string, ref: string, path: string, maximumBytes = maximumFileBytes): string | null | undefined
/// ```
pub fn committed_text(
    _root_1: &str,
    _ts_ref_2: &str,
    _path_3: &str,
    _maximum_bytes_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "committedText")
}

/// ```typescript
/// readManifest(source: string | undefined): ReturnType<typeof parsePackageManifest> | undefined
/// ```
pub fn read_manifest(_source_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// npmLock(root: string, head: string, directory: string)
/// ```
pub fn npm_lock(
    _root_1: &str,
    _head_2: &str,
    _directory_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "npmLock")
}

/// ```typescript
/// callback_52_36(lockfile)
/// ```
pub fn npm_lock_callback_52_36(
    _lockfile_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_36")
}

/// ```typescript
/// callback_57_27(source)
/// ```
pub fn npm_lock_callback_57_27(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_27")
}

/// ```typescript
/// callback_58_41(source)
/// ```
pub fn npm_lock_callback_58_41(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_41")
}

/// ```typescript
/// manifestLock(root: string, head: string, directory: string)
/// ```
pub fn manifest_lock(
    _root_1: &str,
    _head_2: &str,
    _directory_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "manifestLock")
}

/// ```typescript
/// callback_70_24(pattern)
/// ```
pub fn manifest_lock_callback_70_24(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_24")
}

/// ```typescript
/// manifestFindings(root: string, refs: ReturnType<typeof reviewRange>, path: string, contents: string, beforePath: string)
/// ```
pub fn manifest_findings(
    _root_1: &str,
    _refs_2: &serde_json::Value,
    _path_3: &str,
    _contents_4: &str,
    _before_path_5: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "manifestFindings")
}

/// ```typescript
/// callback_86_51(rule)
/// ```
pub fn manifest_findings_callback_86_51(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_51")
}

/// ```typescript
/// callback_102_48(entry): Finding
/// ```
pub fn manifest_findings_callback_102_48(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "callback_102_48")
}

/// ```typescript
/// renamedPaths(root: string, range: string): Map<string, string>
/// ```
pub fn renamed_paths(_root_1: &str, _range_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renamedPaths")
}

/// ```typescript
/// reviewPath(root: string, refs: ReturnType<typeof reviewRange>, path: string, beforePath: string): Promise<Finding[]>
/// ```
pub fn review_path(
    _root_1: &str,
    _refs_2: &serde_json::Value,
    _path_3: &str,
    _before_path_4: &str,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "reviewPath")
}

/// ```typescript
/// reviewFindings(root: string, refs: ReturnType<typeof reviewRange>, introduced: DiffResult["introduced"]): Promise<Finding[]>
/// ```
pub fn review_findings(
    _root_1: &str,
    _refs_2: &serde_json::Value,
    _introduced_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "reviewFindings")
}

/// ```typescript
/// callback_156_44(path)
/// ```
pub fn review_findings_callback_156_44(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_44")
}

/// ```typescript
/// key({ ruleId, location }: Finding)
/// ```
pub fn review_findings_key(
    _binding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "key")
}

/// ```typescript
/// callback_165_73(finding)
/// ```
pub fn review_findings_callback_165_73(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_73")
}

/// ```typescript
/// callback_166_10(first, second)
/// ```
pub fn review_findings_callback_166_10(
    _first_1: &serde_json::Value,
    _second_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_10")
}

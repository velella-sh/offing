//! Scaffold for `src/detectors/python/notebooks.ts`.

const SOURCE: &str = "src/detectors/python/notebooks.ts";

/// ```typescript
/// notebookFiles(root: string): Promise<string[]>
/// ```
pub fn notebook_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "notebookFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn notebook_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_43_38(left, right)
/// ```
pub fn notebook_files_walk_callback_43_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_38")
}

/// ```typescript
/// toScan(path: string, relative: string, notebook: Notebook): NotebookScan
/// ```
pub fn to_scan(
    _path_1: &str,
    _relative_2: &str,
    _notebook_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toScan")
}

/// ```typescript
/// scanNotebooks(root: string, unclassified: DetectorUnclassifiedReference[]): Promise<NotebookScan[]>
/// ```
pub fn scan_notebooks(
    _root_1: &str,
    _unclassified_2: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanNotebooks")
}

/// ```typescript
/// skip(reason: string): void
/// ```
pub fn scan_notebooks_skip(_reason_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "skip")
}

/// ```typescript
/// notebookUsages(notebooks: readonly NotebookScan[], contracts: readonly SourceUsageContract[]): Promise<Map<string, SourceUsage[]>>
/// ```
pub fn notebook_usages(
    _notebooks_1: &[serde_json::Value],
    _contracts_2: &[crate::types::SourceUsageContract],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "notebookUsages")
}

/// ```typescript
/// callback_105_62({ id })
/// ```
pub fn notebook_usages_callback_105_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_62")
}

/// ```typescript
/// callback_108_29(line)
/// ```
pub fn notebook_usages_callback_108_29(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_29")
}

//! Scaffold for `src/detectors/github-actions-local.ts`.

const SOURCE: &str = "src/detectors/github-actions-local.ts";

/// ```typescript
/// localUses(contents: string): { target: string; line: number }[]
/// ```
pub fn local_uses(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "localUses")
}

/// ```typescript
/// callback_33_42(text, index)
/// ```
pub fn local_uses_callback_33_42(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_42")
}

/// ```typescript
/// outside(root: string, path: string): boolean
/// ```
pub fn outside(_root_1: &str, _path_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "outside")
}

/// ```typescript
/// readAction(root: string, folder: string): Promise<LocalFile | string>
/// ```
pub fn read_action(_root_1: &str, _folder_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readAction")
}

/// ```typescript
/// target(root: string, workflows: ReadonlyMap<string, LocalFile>, name: string): Promise<LocalFile | string>
/// ```
pub fn target(
    _root_1: &str,
    _workflows_2: &serde_json::Value,
    _name_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "target")
}

/// ```typescript
/// walk({ root, workflows, seen, result }: Walk, starts: readonly LocalFile[]): Promise<void>
/// ```
pub fn walk(
    _binding_1: &serde_json::Value,
    _starts_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_87_36(file)
/// ```
pub fn walk_callback_87_36(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_36")
}

/// ```typescript
/// refusal(node: Node, above: readonly string[], next: string, seen: ReadonlySet<string>): string | undefined
/// ```
pub fn refusal(
    _node_1: &serde_json::Value,
    _above_2: &[String],
    _next_3: &str,
    _seen_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusal")
}

/// ```typescript
/// followLocalReferences(root: string, files: readonly string[])
/// ```
pub fn follow_local_references(
    _root_1: &str,
    _files_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "followLocalReferences")
}

/// ```typescript
/// callback_123_15(file)
/// ```
pub fn follow_local_references_callback_123_15(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_15")
}

/// ```typescript
/// callback_125_44({ contents })
/// ```
pub fn follow_local_references_callback_125_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_44")
}

/// ```typescript
/// callback_125_86({ target })
/// ```
pub fn follow_local_references_callback_125_44_callback_125_86(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_86")
}

/// ```typescript
/// callback_128_38(file)
/// ```
pub fn follow_local_references_callback_128_38(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_38")
}

/// ```typescript
/// callback_135_22({ path })
/// ```
pub fn follow_local_references_callback_135_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_22")
}

/// ```typescript
/// withLocalPaths(findings: readonly DetectorFinding[], chains: LocalReferences["chains"]): DetectorFinding[]
/// ```
pub fn with_local_paths(
    _findings_1: &[crate::types::DetectorFinding],
    _chains_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "withLocalPaths")
}

/// ```typescript
/// callback_147_23(finding)
/// ```
pub fn with_local_paths_callback_147_23(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_23")
}

//! Scaffold for `src/support-matrix-verification/commitments.ts`.

const SOURCE: &str = "src/support-matrix-verification/commitments.ts";

/// ```typescript
/// runtimeVersion(value: string): string | undefined
/// ```
pub fn runtime_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runtimeVersion")
}

/// ```typescript
/// supportConstraints(occurrences: readonly UpgradeOccurrence[]): SupportDeclaration[]
/// ```
pub fn support_constraints(
    _occurrences_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "supportConstraints")
}

/// ```typescript
/// callback_27_30({ ecosystem, source, slot, workspace, location, declared })
/// ```
pub fn support_constraints_callback_27_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_30")
}

/// ```typescript
/// readCommitments(root: string): Promise<SupportDeclaration[]>
/// ```
pub fn read_commitments(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readCommitments")
}

/// ```typescript
/// stat(path: string)
/// ```
pub fn read_commitments_stat(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stat")
}

/// ```typescript
/// callback_36_35(error: NodeJS.ErrnoException)
/// ```
pub fn read_commitments_stat_callback_36_35(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_35")
}

/// ```typescript
/// workspaceDeclarations(key: unknown, value: unknown, lines: LineCounter): SupportDeclaration[]
/// ```
pub fn workspace_declarations(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workspaceDeclarations")
}

/// ```typescript
/// callback_50_48(runtime)
/// ```
pub fn workspace_declarations_callback_50_48(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_48")
}

/// ```typescript
/// callback_53_35(item)
/// ```
pub fn workspace_declarations_callback_50_48_callback_53_35(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_35")
}

/// ```typescript
/// parseCommitments(contents: string): SupportDeclaration[]
/// ```
pub fn parse_commitments(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCommitments")
}

/// ```typescript
/// callback_77_35({ key, value })
/// ```
pub fn parse_commitments_callback_77_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_35")
}

/// ```typescript
/// constraintAccepts({ runtime, value }: SupportDeclaration, version: string): boolean | undefined
/// ```
pub fn constraint_accepts(
    _binding_1: &serde_json::Value,
    _version_2: &str,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "constraintAccepts")
}

/// ```typescript
/// commitmentState(sources: readonly SupportDeclaration[], version: string)
/// ```
pub fn commitment_state(
    _sources_1: &[serde_json::Value],
    _version_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commitmentState")
}

/// ```typescript
/// callback_87_33(entry)
/// ```
pub fn commitment_state_callback_87_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_33")
}

/// ```typescript
/// callback_89_13({ source })
/// ```
pub fn commitment_state_callback_89_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_13")
}

/// ```typescript
/// callback_90_10(entry)
/// ```
pub fn commitment_state_callback_90_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_10")
}

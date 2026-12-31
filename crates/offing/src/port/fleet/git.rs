//! Scaffold for `src/fleet/git.ts`.

const SOURCE: &str = "src/fleet/git.ts";

/// ```typescript
/// isMissingGit(error: unknown): boolean
/// ```
pub fn is_missing_git(_error_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMissingGit")
}

/// ```typescript
/// createGitEnv(credential: string | undefined)
/// ```
pub fn create_git_env(_credential_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createGitEnv")
}

/// ```typescript
/// callback_15_54([name])
/// ```
pub fn create_git_env_callback_15_54(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_54")
}

/// ```typescript
/// git(directory: string, args: readonly string[], credential?: string): Promise<string>
/// ```
pub fn git(
    _directory_1: &str,
    _args_2: &[String],
    _credential_3: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// isSafeTreePath(path: string): boolean
/// ```
pub fn is_safe_tree_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSafeTreePath")
}

/// ```typescript
/// callback_63_5(part)
/// ```
pub fn is_safe_tree_path_callback_63_5(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_5")
}

/// ```typescript
/// callback_69_30(character)
/// ```
pub fn is_safe_tree_path_callback_63_5_callback_69_30(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_30")
}

/// ```typescript
/// keepInputs(root: string, selection: FleetSelection, prefix = ""): Promise<void>
/// ```
pub fn keep_inputs(
    _root_1: &str,
    _selection_2: &serde_json::Value,
    _prefix_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "keepInputs")
}

/// ```typescript
/// size(path: string): Promise<number>
/// ```
pub fn size(_path_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "size")
}

/// ```typescript
/// fetchSparseTree(clone: URL, commit: string, directory: string, selection: FleetSelection, credential?: string): Promise<number>
/// ```
pub fn fetch_sparse_tree(
    _clone_1: &serde_json::Value,
    _commit_2: &str,
    _directory_3: &str,
    _selection_4: &serde_json::Value,
    _credential_5: Option<&str>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fetchSparseTree")
}

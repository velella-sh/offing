//! Scaffold for `src/migrate/worktree.ts`.

const SOURCE: &str = "src/migrate/worktree.ts";

/// ```typescript
/// git(args: string[], cwd: string, input?: string): Promise<string>
/// ```
pub fn git(_args_1: &[String], _cwd_2: &str, _input_3: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// prepareWorktree(repositoryPath: string, commit: string, worktreePath: string): Promise<void>
/// ```
pub fn prepare_worktree(
    _repository_path_1: &str,
    _commit_2: &str,
    _worktree_path_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "prepareWorktree")
}

/// ```typescript
/// discardWorktree(repositoryPath: string, worktreePath: string): Promise<void>
/// ```
pub fn discard_worktree(_repository_path_1: &str, _worktree_path_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "discardWorktree")
}

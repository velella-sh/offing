//! Scaffold for `src/autopilot/worktree.ts`.

const SOURCE: &str = "src/autopilot/worktree.ts";

/// ```typescript
/// restrictedGit(): Git
/// ```
pub fn restricted_git() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "restrictedGit")
}

/// ```typescript
/// callback_34_10(root, ...args)
/// ```
pub fn restricted_git_callback_34_10(
    _root_1: &serde_json::Value,
    _args_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_10")
}

/// ```typescript
/// trackedAutopilotTestFiles(root: string): Promise<string[]>
/// ```
pub fn tracked_autopilot_test_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "trackedAutopilotTestFiles")
}

/// ```typescript
/// callback_43_7(path)
/// ```
pub fn tracked_autopilot_test_files_callback_43_7(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_7")
}

/// ```typescript
/// withoutFilters(git: Git, root: string): Promise<Git>
/// ```
pub fn without_filters(
    _git_1: &serde_json::Value,
    _root_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withoutFilters")
}

/// ```typescript
/// callback_56_42(filter)
/// ```
pub fn without_filters_callback_56_42(
    _filter_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_42")
}

/// ```typescript
/// callback_57_65(setting)
/// ```
pub fn without_filters_callback_56_42_callback_57_65(
    _setting_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_65")
}

/// ```typescript
/// callback_59_10(cwd, ...args)
/// ```
pub fn without_filters_callback_59_10(
    _cwd_1: &serde_json::Value,
    _args_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_10")
}

/// ```typescript
/// repositoryRoot(git: Git, path: string): Promise<string>
/// ```
pub fn repository_root(_git_1: &serde_json::Value, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryRoot")
}

/// ```typescript
/// callback_63_70()
/// ```
pub fn repository_root_callback_63_70() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_70")
}

/// ```typescript
/// dirtyTree(): never
/// ```
pub fn dirty_tree() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dirtyTree")
}

/// ```typescript
/// runLocation(directory: string, id: string)
/// ```
pub fn run_location(_directory_1: &str, _id_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runLocation")
}

/// ```typescript
/// withoutHooks(git: Git, recordPath: string): Git
/// ```
pub fn without_hooks(
    _git_1: &serde_json::Value,
    _record_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withoutHooks")
}

/// ```typescript
/// callback_85_10(cwd, ...args)
/// ```
pub fn without_hooks_callback_85_10(
    _cwd_1: &serde_json::Value,
    _args_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_10")
}

/// ```typescript
/// saveRecord(file: string, run: AutopilotRun): Promise<void>
/// ```
pub fn save_record(_file_1: &str, _run_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "saveRecord")
}

/// ```typescript
/// removeRunTree(git: Git, root: string, path: string): Promise<void>
/// ```
pub fn remove_run_tree(
    _git_1: &serde_json::Value,
    _root_2: &str,
    _path_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "removeRunTree")
}

/// ```typescript
/// deleteRunBranch(git: Git, root: string, branch: string, baseCommit: string): Promise<void>
/// ```
pub fn delete_run_branch(
    _git_1: &serde_json::Value,
    _root_2: &str,
    _branch_3: &str,
    _base_commit_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "deleteRunBranch")
}

/// ```typescript
/// callback_111_62()
/// ```
pub fn delete_run_branch_callback_111_62() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_62")
}

/// ```typescript
/// withAutopilotWorktree(path: string, run: AutopilotRun, prepare: (tree: string, checkout: AutopilotCheckout) => Promise<void>)
/// ```
pub fn with_autopilot_worktree(
    _path_1: &str,
    _run_2: &serde_json::Value,
    _prepare_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withAutopilotWorktree")
}

/// ```typescript
/// callback_130_94()
/// ```
pub fn with_autopilot_worktree_callback_130_94() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_94")
}

/// ```typescript
/// git(...args)
/// ```
pub fn with_autopilot_worktree_git(
    _args_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// readBaseCommit(location: ReturnType<typeof runLocation>): Promise<string>
/// ```
pub fn read_base_commit(_location_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readBaseCommit")
}

/// ```typescript
/// registeredTrees(git: Git, root: string, temporary: string)
/// ```
pub fn registered_trees(
    _git_1: &serde_json::Value,
    _root_2: &str,
    _temporary_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "registeredTrees")
}

/// ```typescript
/// callback_182_39(entry)
/// ```
pub fn registered_trees_callback_182_39(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_182_39")
}

/// ```typescript
/// callback_184_29(field)
/// ```
pub fn registered_trees_callback_182_39_callback_184_29(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_29")
}

/// ```typescript
/// findRun(path: string, id: string | undefined)
/// ```
pub fn find_run(_path_1: &str, _id_2: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findRun")
}

/// ```typescript
/// callback_199_83(tree)
/// ```
pub fn find_run_callback_199_83(
    _tree_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_83")
}

/// ```typescript
/// callback_202_77(tree)
/// ```
pub fn find_run_callback_202_77(
    _tree_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_77")
}

/// ```typescript
/// scanRecordedBase(git: Git, root: string, base: string): Promise<ScanResult>
/// ```
pub fn scan_recorded_base(
    _git_1: &serde_json::Value,
    _root_2: &str,
    _base_3: &str,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanRecordedBase")
}

/// ```typescript
/// resumeAutopilotWorktree(path: string, id: string, resume: (tree: string, checkout: AutopilotCheckout, run: AutopilotRun, before: ScanResult) => Promise<void>)
/// ```
pub fn resume_autopilot_worktree(
    _path_1: &str,
    _id_2: &str,
    _resume_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resumeAutopilotWorktree")
}

/// ```typescript
/// callback_229_40()
/// ```
pub fn resume_autopilot_worktree_callback_229_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_229_40")
}

/// ```typescript
/// callback_230_44()
/// ```
pub fn resume_autopilot_worktree_callback_230_44() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_230_44")
}

/// ```typescript
/// callback_235_64()
/// ```
pub fn resume_autopilot_worktree_callback_235_64() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_64")
}

/// ```typescript
/// git(...args: string[])
/// ```
pub fn resume_autopilot_worktree_git(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// checkReplayCheckout(checkout: AutopilotCheckout, branch: string, head: string, base: string)
/// ```
pub fn check_replay_checkout(
    _checkout_1: &serde_json::Value,
    _branch_2: &str,
    _head_3: &str,
    _base_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkReplayCheckout")
}

/// ```typescript
/// callback_257_52()
/// ```
pub fn check_replay_checkout_callback_257_52() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_257_52")
}

/// ```typescript
/// callback_260_7()
/// ```
pub fn check_replay_checkout_callback_260_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_260_7")
}

/// ```typescript
/// callback_261_7()
/// ```
pub fn check_replay_checkout_callback_261_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_261_7")
}

/// ```typescript
/// undoAutopilotWorktree(path: string, id: string | undefined): Promise<string>
/// ```
pub fn undo_autopilot_worktree(_path_1: &str, _id_2: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "undoAutopilotWorktree")
}

/// ```typescript
/// callback_271_59()
/// ```
pub fn undo_autopilot_worktree_callback_271_59() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_271_59")
}

/// ```typescript
/// callback_272_20(name)
/// ```
pub fn undo_autopilot_worktree_callback_272_20(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_20")
}

/// ```typescript
/// callback_275_59()
/// ```
pub fn undo_autopilot_worktree_callback_275_59() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_275_59")
}

/// ```typescript
/// callback_278_40()
/// ```
pub fn undo_autopilot_worktree_callback_278_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_40")
}

/// ```typescript
/// callback_279_67()
/// ```
pub fn undo_autopilot_worktree_callback_279_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_279_67")
}

/// ```typescript
/// scanLoopCheckout(tree: string): Promise<ScanResult>
/// ```
pub fn scan_loop_checkout(_tree_1: &str) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanLoopCheckout")
}

/// ```typescript
/// recordLoopEvidence(checkout: AutopilotCheckout, name: string, value: unknown, redact: (text: string) => string): Promise<void>
/// ```
pub fn record_loop_evidence(
    _checkout_1: &serde_json::Value,
    _name_2: &str,
    _value_3: &serde_json::Value,
    _redact_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "recordLoopEvidence")
}

/// ```typescript
/// callback_302_38(_key, item: unknown)
/// ```
pub fn record_loop_evidence_callback_302_38(
    _key_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_302_38")
}

/// ```typescript
/// commitStaged(checkout: AutopilotCheckout, message: string, permits: (path: string) => boolean)
/// ```
pub fn commit_staged(
    _checkout_1: &serde_json::Value,
    _message_2: &str,
    _permits_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commitStaged")
}

/// ```typescript
/// commitReplayTurn(checkout: AutopilotCheckout, files: readonly string[], number: number, driver = "replay")
/// ```
pub fn commit_replay_turn(
    _checkout_1: &serde_json::Value,
    _files_2: &[String],
    _number_3: f64,
    _driver_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "commitReplayTurn")
}

/// ```typescript
/// callback_336_78(path)
/// ```
pub fn commit_replay_turn_callback_336_78(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_336_78")
}

/// ```typescript
/// commitCodemods(checkout: AutopilotCheckout, before: ScanResult, selected: ReadonlySet<string>, permits: (path: string) => boolean, privateText: (text: string) => boolean, redact: (text: string) => string): Promise<ScanResult>
/// ```
pub fn commit_codemods(
    _checkout_1: &serde_json::Value,
    _before_2: &crate::types::ScanResult,
    _selected_3: &serde_json::Value,
    _permits_4: &serde_json::Value,
    _private_text_5: &serde_json::Value,
    _redact_6: &serde_json::Value,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "commitCodemods")
}

/// ```typescript
/// callback_347_64({ id })
/// ```
pub fn commit_codemods_callback_347_64(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_347_64")
}

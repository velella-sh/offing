//! Scaffold for `src/fix/transitive.ts`.

const SOURCE: &str = "src/fix/transitive.ts";

/// ```typescript
/// isLockName(name: string): name is LockName
/// ```
pub fn is_lock_name(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLockName")
}

/// ```typescript
/// runPackageManager(command, args, cwd)
/// ```
pub fn run_package_manager(
    _command_1: &serde_json::Value,
    _args_2: &serde_json::Value,
    _cwd_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runPackageManager")
}

/// ```typescript
/// isPresent(root: string, name: string): Promise<boolean>
/// ```
pub fn is_present(_root_1: &str, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPresent")
}

/// ```typescript
/// callback_73_47()
/// ```
pub fn is_present_callback_73_47() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_47")
}

/// ```typescript
/// lockfileName(root: string): Promise<LockName | undefined>
/// ```
pub fn lockfile_name(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lockfileName")
}

/// ```typescript
/// regularFile(root: string, name: string): Promise<{ text: string } | { reason: string }>
/// ```
pub fn regular_file(_root_1: &str, _name_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "regularFile")
}

/// ```typescript
/// callback_87_45()
/// ```
pub fn regular_file_callback_87_45() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_45")
}

/// ```typescript
/// unsupported(root: string, manifest: string, lockName: LockName, lock: string)
/// ```
pub fn unsupported(
    _root_1: &str,
    _manifest_2: &str,
    _lock_name_3: &serde_json::Value,
    _lock_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unsupported")
}

/// ```typescript
/// readProject(root: string): Promise<Project | string>
/// ```
pub fn read_project(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readProject")
}

/// ```typescript
/// alreadyPinned(manifest: string, section: readonly string[], name: string): boolean
/// ```
pub fn already_pinned(
    _manifest_1: &str,
    _section_2: &[String],
    _name_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "alreadyPinned")
}

/// ```typescript
/// mentions(entry: unknown): boolean
/// ```
pub fn already_pinned_mentions(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "mentions")
}

/// ```typescript
/// callback_122_7([key, nested])
/// ```
pub fn already_pinned_mentions_callback_122_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_7")
}

/// ```typescript
/// withOverride(manifest: string, section: readonly string[], name: string, version: string): string
/// ```
pub fn with_override(
    _manifest_1: &str,
    _section_2: &[String],
    _name_3: &str,
    _version_4: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withOverride")
}

/// ```typescript
/// forgetLocked(lock: string, name: string): string
/// ```
pub fn forget_locked(_lock_1: &str, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "forgetLocked")
}

/// ```typescript
/// visit(tree: Record<string, unknown>): void
/// ```
pub fn forget_locked_visit(_tree_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// view(run: PackageManagerRun, cwd: string, spec: string, ...fields: string[]): Promise<unknown>
/// ```
pub fn view(
    _run_1: &serde_json::Value,
    _cwd_2: &str,
    _spec_3: &str,
    _fields_4: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "view")
}

/// ```typescript
/// parentRanges(run: PackageManagerRun, cwd: string, name: string): Promise<{ parent: string; range: string }[] | string>
/// ```
pub fn parent_ranges(
    _run_1: &serde_json::Value,
    _cwd_2: &str,
    _name_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parentRanges")
}

/// ```typescript
/// callback_170_49([a], [b])
/// ```
pub fn parent_ranges_callback_170_49(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_49")
}

/// ```typescript
/// callback_178_36(field)
/// ```
pub fn parent_ranges_callback_178_36(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_36")
}

/// ```typescript
/// callback_179_22(field)
/// ```
pub fn parent_ranges_callback_179_22(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_22")
}

/// ```typescript
/// override(run: PackageManagerRun, cwd: string, manager: Manager, lockName: LockName, name: string, affected: (version: string) => boolean): Promise<string | undefined>
/// ```
pub fn ts_override(
    _run_1: &serde_json::Value,
    _cwd_2: &str,
    _manager_3: &serde_json::Value,
    _lock_name_4: &serde_json::Value,
    _name_5: &str,
    _affected_6: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "override")
}

/// ```typescript
/// callback_208_78(entry)
/// ```
pub fn override_callback_208_78(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_78")
}

/// ```typescript
/// callback_210_29(version)
/// ```
pub fn override_callback_210_29(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_210_29")
}

/// ```typescript
/// callback_212_7(version)
/// ```
pub fn override_callback_212_7(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_7")
}

/// ```typescript
/// callback_213_75(r)
/// ```
pub fn override_callback_212_7_callback_213_75(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_75")
}

/// ```typescript
/// callback_216_30({ parent, range })
/// ```
pub fn override_callback_216_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_216_30")
}

/// ```typescript
/// transitivePackages(result: ScanResult)
/// ```
pub fn transitive_packages(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "transitivePackages")
}

/// ```typescript
/// callback_243_56(rule)
/// ```
pub fn transitive_packages_callback_243_56(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_243_56")
}

/// ```typescript
/// callback_253_29([a], [b])
/// ```
pub fn transitive_packages_callback_253_29(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_29")
}

/// ```typescript
/// pin(cwd: string, manifest: string, section: readonly string[], name: string): Promise<string>
/// ```
pub fn pin(
    _cwd_1: &str,
    _manifest_2: &str,
    _section_3: &[String],
    _name_4: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pin")
}

/// ```typescript
/// planTransitiveOverrides(result: ScanResult, refuse: Refuse, run: PackageManagerRun = runPackageManager): Promise<FilePatch[]>
/// ```
pub fn plan_transitive_overrides(
    _result_1: &crate::types::ScanResult,
    _refuse_2: &serde_json::Value,
    _run_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planTransitiveOverrides")
}

/// ```typescript
/// decline(findings: Finding[], reason: string): void
/// ```
pub fn plan_transitive_overrides_decline(
    _findings_1: &[crate::types::Finding],
    _reason_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_278_32([, entry])
/// ```
pub fn plan_transitive_overrides_callback_278_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_32")
}

/// ```typescript
/// callback_293_38(finding)
/// ```
pub fn plan_transitive_overrides_callback_293_38(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_293_38")
}

/// ```typescript
/// callback_295_25(finding)
/// ```
pub fn plan_transitive_overrides_callback_295_25(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_295_25")
}

/// ```typescript
/// affected(version: string)
/// ```
pub fn plan_transitive_overrides_affected(
    _version_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "affected")
}

/// ```typescript
/// callback_299_55(range)
/// ```
pub fn plan_transitive_overrides_affected_callback_299_55(
    _range_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_299_55")
}

/// ```typescript
/// callback_301_9(error: unknown)
/// ```
pub fn plan_transitive_overrides_callback_301_9(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_9")
}

/// ```typescript
/// callback_309_7(patch)
/// ```
pub fn plan_transitive_overrides_callback_309_7(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_7")
}

/// ```typescript
/// addTransitiveOverrides(result: ScanResult, plan: FixPlan, run?: PackageManagerRun)
/// ```
pub fn add_transitive_overrides(
    _result_1: &crate::types::ScanResult,
    _plan_2: &serde_json::Value,
    _run_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "addTransitiveOverrides")
}

/// ```typescript
/// refuse(finding, reason)
/// ```
pub fn add_transitive_overrides_refuse(
    _finding_1: &serde_json::Value,
    _reason_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "refuse")
}

/// ```typescript
/// callback_330_20({ path })
/// ```
pub fn add_transitive_overrides_callback_330_20(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_330_20")
}

/// ```typescript
/// callback_330_52(patch)
/// ```
pub fn add_transitive_overrides_callback_330_20_callback_330_52(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_330_52")
}

/// ```typescript
/// callback_334_36(patch)
/// ```
pub fn add_transitive_overrides_callback_334_36(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_36")
}

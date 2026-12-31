//! Scaffold for `src/fleet/rollout/index.ts`.

const SOURCE: &str = "src/fleet/rollout/index.ts";

/// ```typescript
/// callback_14_48(name)
/// ```
pub fn callback_14_48(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_48")
}

/// ```typescript
/// resolveCheckouts(source: unknown): Promise<ReadonlyMap<string, string>>
/// ```
pub fn resolve_checkouts(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveCheckouts")
}

/// ```typescript
/// repository(name: string): FleetRepository
/// ```
pub fn repository(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repository")
}

/// ```typescript
/// rootFor(checkouts: ReadonlyMap<string, string>, name: string): string
/// ```
pub fn root_for(_checkouts_1: &serde_json::Value, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rootFor")
}

/// ```typescript
/// localRolloutHost(checkouts: ReadonlyMap<string, string>): FleetHost
/// ```
pub fn local_rollout_host(
    _checkouts_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localRolloutHost")
}

/// ```typescript
/// listRepositories(namespace)
/// ```
pub fn local_rollout_host_list_repositories(
    _namespace_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "listRepositories")
}

/// ```typescript
/// callback_50_38(name)
/// ```
pub fn local_rollout_host_list_repositories_callback_50_38(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_38")
}

/// ```typescript
/// readDefaultBranchHead({ name })
/// ```
pub fn local_rollout_host_read_default_branch_head(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDefaultBranchHead")
}

/// ```typescript
/// callback_54_37()
/// ```
pub fn local_rollout_host_read_default_branch_head_callback_54_37()
-> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_37")
}

/// ```typescript
/// fetchFilesAtCommit({ name }, commit, directory)
/// ```
pub fn local_rollout_host_fetch_files_at_commit(
    _binding_1: &serde_json::Value,
    _commit_2: &serde_json::Value,
    _directory_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fetchFilesAtCommit")
}

/// ```typescript
/// callback_57_65(tree)
/// ```
pub fn local_rollout_host_fetch_files_at_commit_callback_57_65(
    _tree_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_65")
}

/// ```typescript
/// proposalAdapter(host: FleetHost): ProposeRepository
/// ```
pub fn proposal_adapter(_host_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposalAdapter")
}

/// ```typescript
/// callback_64_10({ repository: name, base, installation, template })
/// ```
pub fn proposal_adapter_callback_64_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_10")
}

/// ```typescript
/// callback_66_49(root)
/// ```
pub fn proposal_adapter_callback_64_10_callback_66_49(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_49")
}

/// ```typescript
/// adoptionPlan(host: FleetHost, namespace: string, selection: NonNullable<Parameters<typeof inventoryRollout>[2]>, options: Parameters<typeof planRollout>[1]): Promise<
///   {
///     schemaVersion: typeof rolloutVersion;
///     inventory: Awaited<ReturnType<typeof inventoryRollout>>;
///     centralTemplate: Awaited<ReturnType<typeof centralTemplateDraft>>;
///   } & Awaited<ReturnType<typeof planRollout>>
/// >
/// ```
pub fn adoption_plan(
    _host_1: &serde_json::Value,
    _namespace_2: &str,
    _selection_3: &serde_json::Value,
    _options_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "adoptionPlan")
}

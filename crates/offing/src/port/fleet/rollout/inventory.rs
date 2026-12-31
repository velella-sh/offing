//! Scaffold for `src/fleet/rollout/inventory.ts`.

const SOURCE: &str = "src/fleet/rollout/inventory.ts";

/// ```typescript
/// includes(path)
/// ```
pub fn includes(_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// missing(error: unknown): boolean
/// ```
pub fn missing(_error_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "missing")
}

/// ```typescript
/// parseTree(directory: string): Promise<WorkflowTree>
/// ```
pub fn parse_tree(_directory_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseTree")
}

/// ```typescript
/// callback_58_98(error: unknown)
/// ```
pub fn parse_tree_callback_58_98(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_98")
}

/// ```typescript
/// callback_63_34(a, b)
/// ```
pub fn parse_tree_callback_63_34(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_34")
}

/// ```typescript
/// fetchTree(host: FleetHost, input: FleetInput, commit: string): Promise<WorkflowTree | undefined>
/// ```
pub fn fetch_tree(
    _host_1: &serde_json::Value,
    _input_2: &serde_json::Value,
    _commit_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fetchTree")
}

/// ```typescript
/// treeReader(host: FleetHost, repos: ReadonlyMap<string, FleetInput>)
/// ```
pub fn tree_reader(
    _host_1: &serde_json::Value,
    _repos_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "treeReader")
}

/// ```typescript
/// callback_90_10({ repository, commit }: Omit<WorkflowLocation, "path">)
/// ```
pub fn tree_reader_callback_90_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_10")
}

/// ```typescript
/// refReader(host: FleetHost): ResolveWorkflowRef | undefined
/// ```
pub fn ref_reader(_host_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "refReader")
}

/// ```typescript
/// callback_108_10(repository, ref)
/// ```
pub fn ref_reader_callback_108_10(
    _repository_1: &serde_json::Value,
    _ts_ref_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_10")
}

/// ```typescript
/// callback_113_13(commit)
/// ```
pub fn ref_reader_callback_108_10_callback_113_13(
    _commit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_13")
}

/// ```typescript
/// callback_114_14()
/// ```
pub fn ref_reader_callback_108_10_callback_114_14() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_14")
}

/// ```typescript
/// installationStatus(installations: readonly Installation[], expectedPin?: string): Status
/// ```
pub fn installation_status(
    _installations_1: &[serde_json::Value],
    _expected_pin_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "installationStatus")
}

/// ```typescript
/// callback_122_42({ actionPin })
/// ```
pub fn installation_status_callback_122_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_42")
}

/// ```typescript
/// callback_123_26({ movingReference })
/// ```
pub fn installation_status_callback_123_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_26")
}

/// ```typescript
/// callback_125_29({ via })
/// ```
pub fn installation_status_callback_125_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_29")
}

/// ```typescript
/// pinnedHead(host: FleetHost, input: FleetInput): Promise<string | null>
/// ```
pub fn pinned_head(
    _host_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pinnedHead")
}

/// ```typescript
/// callback_129_75()
/// ```
pub fn pinned_head_callback_129_75() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_75")
}

/// ```typescript
/// inventoryRow(host: FleetHost, input: FleetInput, options: InventoryOptions, reader: { readonly read: ReturnType<typeof treeReader>; readonly resolveRef: ResolveWorkflowRef | undefined }): Promise<InventoryRow>
/// ```
pub fn inventory_row(
    _host_1: &serde_json::Value,
    _input_2: &serde_json::Value,
    _options_3: &serde_json::Value,
    _reader_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inventoryRow")
}

/// ```typescript
/// sharedTemplates(rows: readonly InventoryRow[]): SharedTemplate[]
/// ```
pub fn shared_templates(
    _rows_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sharedTemplates")
}

/// ```typescript
/// callback_178_11([a], [b])
/// ```
pub fn shared_templates_callback_178_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_11")
}

/// ```typescript
/// callback_179_10([, { location, callers }])
/// ```
pub fn shared_templates_callback_179_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_10")
}

/// ```typescript
/// coverage(rows: readonly InventoryRow[])
/// ```
pub fn coverage(_rows_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "coverage")
}

/// ```typescript
/// callback_184_5({ status })
/// ```
pub fn coverage_callback_184_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_5")
}

/// ```typescript
/// callback_186_41({ status })
/// ```
pub fn coverage_callback_186_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_186_41")
}

/// ```typescript
/// callback_187_51({ status })
/// ```
pub fn coverage_callback_187_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_187_51")
}

/// ```typescript
/// inventoryRollout(host: FleetHost, namespace: string, options: InventoryOptions = {})
/// ```
pub fn inventory_rollout(
    _host_1: &serde_json::Value,
    _namespace_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inventoryRollout")
}

/// ```typescript
/// callback_201_44(a, b)
/// ```
pub fn inventory_rollout_callback_201_44(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_44")
}

/// ```typescript
/// callback_206_59()
/// ```
pub fn inventory_rollout_callback_206_59() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_59")
}

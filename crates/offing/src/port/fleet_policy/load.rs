//! Scaffold for `src/fleet-policy/load.ts`.

const SOURCE: &str = "src/fleet-policy/load.ts";

/// ```typescript
/// requiredFile(path: string): Promise<string>
/// ```
pub fn required_file(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "requiredFile")
}

/// ```typescript
/// rootedFile(root: string, path: string): Promise<string>
/// ```
pub fn rooted_file(_root_1: &str, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rootedFile")
}

/// ```typescript
/// ownerTeams(root: string): Promise<string[]>
/// ```
pub fn owner_teams(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ownerTeams")
}

/// ```typescript
/// callback_44_68(error: unknown)
/// ```
pub fn owner_teams_callback_44_68(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_68")
}

/// ```typescript
/// readOrganization(source: string, options: FleetPolicyOptions, root: string)
/// ```
pub fn read_organization(
    _source_1: &str,
    _options_2: &serde_json::Value,
    _root_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readOrganization")
}

/// ```typescript
/// loadFleetPolicy(options: FleetPolicyOptions): Promise<EffectivePolicy | undefined>
/// ```
pub fn load_fleet_policy(
    _options_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "loadFleetPolicy")
}

/// ```typescript
/// callback_95_9()
/// ```
pub fn load_fleet_policy_callback_95_9() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_9")
}

/// ```typescript
/// resolveLifecyclePolicy(options: FleetPolicyOptions): Promise<LifecyclePolicy | undefined>
/// ```
pub fn resolve_lifecycle_policy(
    _options_1: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::LifecyclePolicy>> {
    crate::stub(SOURCE, "resolveLifecyclePolicy")
}

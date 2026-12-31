//! Scaffold for `src/commands/internal/fleet-adoption.ts`.

const SOURCE: &str = "src/commands/internal/fleet-adoption.ts";

/// ```typescript
/// readJson(path: string): Promise<unknown>
/// ```
pub fn read_json(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJson")
}

/// ```typescript
/// templateRef(input: string | undefined): SharedWorkflow | undefined
/// ```
pub fn template_ref(_input_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "templateRef")
}

/// ```typescript
/// planFleetAdoption(host: FleetHost, namespace: string, selection: Parameters<typeof adoptionPlan>[2], options: {
///     checkouts: string | undefined;
///     pilot: string | undefined;
///     wave: string | undefined;
///     failures: string | undefined;
///     template: string | undefined;
///   }): Promise<number>
/// ```
pub fn plan_fleet_adoption(
    _host_1: &serde_json::Value,
    _namespace_2: &str,
    _selection_3: &serde_json::Value,
    _options_4: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "planFleetAdoption")
}

/// ```typescript
/// runFleetRollout(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_fleet_rollout(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runFleetRollout")
}

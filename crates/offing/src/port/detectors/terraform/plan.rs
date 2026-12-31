//! Scaffold for `src/detectors/terraform/plan.ts`.

const SOURCE: &str = "src/detectors/terraform/plan.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// recordAt(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record_at(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "recordAt")
}

/// ```typescript
/// extractStringOrNumber(value: unknown): string | undefined
/// ```
pub fn extract_string_or_number(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "extractStringOrNumber")
}

/// ```typescript
/// stringField(value: unknown): string
/// ```
pub fn string_field(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stringField")
}

/// ```typescript
/// declareEngine(resource: { address: string; type: string; name: string; values: Record<string, unknown> | undefined }, pointer: string, seenAddresses: Set<string>): TerraformPlanEngineDeclaration | undefined
/// ```
pub fn declare_engine(
    _resource_1: &serde_json::Value,
    _pointer_2: &str,
    _seen_addresses_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declareEngine")
}

/// ```typescript
/// engineFromPlannedResource(res: unknown, seenAddresses: Set<string>): TerraformPlanEngineDeclaration | undefined
/// ```
pub fn engine_from_planned_resource(
    _res_1: &serde_json::Value,
    _seen_addresses_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "engineFromPlannedResource")
}

/// ```typescript
/// collectResourcesFromModule(moduleObj: unknown, depth: number, seenAddresses: Set<string>, declarations: TerraformPlanDeclaration[]): void
/// ```
pub fn collect_resources_from_module(
    _module_obj_1: &serde_json::Value,
    _depth_2: f64,
    _seen_addresses_3: &serde_json::Value,
    _declarations_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectResourcesFromModule")
}

/// ```typescript
/// collectCliVersion(data: Record<string, unknown>, declarations: TerraformPlanDeclaration[]): void
/// ```
pub fn collect_cli_version(
    _data_1: &serde_json::Value,
    _declarations_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectCliVersion")
}

/// ```typescript
/// collectProviderConfigs(data: Record<string, unknown>, configuration: Record<string, unknown> | undefined, declarations: TerraformPlanDeclaration[]): void
/// ```
pub fn collect_provider_configs(
    _data_1: &serde_json::Value,
    _configuration_2: Option<&serde_json::Value>,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectProviderConfigs")
}

/// ```typescript
/// requirementConstraint(req: Record<string, unknown>): string | undefined
/// ```
pub fn requirement_constraint(_req_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "requirementConstraint")
}

/// ```typescript
/// collectProviderRequirements(configuration: Record<string, unknown> | undefined, declarations: TerraformPlanDeclaration[]): void
/// ```
pub fn collect_provider_requirements(
    _configuration_1: Option<&serde_json::Value>,
    _declarations_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectProviderRequirements")
}

/// ```typescript
/// callback_208_47(d)
/// ```
pub fn collect_provider_requirements_callback_208_47(
    _d_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_47")
}

/// ```typescript
/// engineFromResourceChange(rc: unknown, index: number, seenAddresses: Set<string>): TerraformPlanEngineDeclaration | undefined
/// ```
pub fn engine_from_resource_change(
    _rc_1: &serde_json::Value,
    _index_2: f64,
    _seen_addresses_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "engineFromResourceChange")
}

/// ```typescript
/// collectResourceChanges(resourceChanges: unknown[], seenAddresses: Set<string>, declarations: TerraformPlanDeclaration[]): void
/// ```
pub fn collect_resource_changes(
    _resource_changes_1: &[serde_json::Value],
    _seen_addresses_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectResourceChanges")
}

/// ```typescript
/// jsonStringLines(contents: string): ReadonlyMap<string, number>
/// ```
pub fn json_string_lines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "jsonStringLines")
}

/// ```typescript
/// planDeclarationLine(lines: ReadonlyMap<string, number>, declaration: TerraformPlanDeclaration): number
/// ```
pub fn plan_declaration_line(
    _lines_1: &serde_json::Value,
    _declaration_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "planDeclarationLine")
}

/// ```typescript
/// parseTerraformPlanJson(contents: string): TerraformPlanDeclaration[]
/// ```
pub fn parse_terraform_plan_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTerraformPlanJson")
}

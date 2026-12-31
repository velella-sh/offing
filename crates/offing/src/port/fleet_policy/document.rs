//! Scaffold for `src/fleet-policy/document.ts`.

const SOURCE: &str = "src/fleet-policy/document.ts";

/// ```typescript
/// schemaValidator(): Promise<ValidateFunction<FleetPolicyDocument>>
/// ```
pub fn schema_validator() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "schemaValidator")
}

/// ```typescript
/// policyLocations(text: string, file: string): PolicyLayer["source"]
/// ```
pub fn policy_locations(_text_1: &str, _file_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "policyLocations")
}

/// ```typescript
/// add(_offset: number, _length: number, line: number, _column: number, path: () => JSONPath)
/// ```
pub fn policy_locations_add(
    _offset_1: f64,
    _length_2: f64,
    _line_3: f64,
    _column_4: f64,
    _path_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// onObjectProperty(key, offset, length, line, column, path)
/// ```
pub fn policy_locations_on_object_property(
    _key_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
    _length_3: &serde_json::Value,
    _line_4: &serde_json::Value,
    _column_5: &serde_json::Value,
    _path_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onObjectProperty")
}

/// ```typescript
/// callback_46_41()
/// ```
pub fn policy_locations_on_object_property_callback_46_41() -> crate::StubResult<serde_json::Value>
{
    crate::stub(SOURCE, "callback_46_41")
}

/// ```typescript
/// callback_49_10(path): PolicySource
/// ```
pub fn policy_locations_callback_49_10(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_10")
}

/// ```typescript
/// parseFleetPolicy(text: string, file: string): Promise<LocatedPolicy>
/// ```
pub fn parse_fleet_policy(_text_1: &str, _file_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFleetPolicy")
}

/// ```typescript
/// makePolicyLayer(name: PolicyLayer["name"], value: LayerRules | undefined, source: PolicyLayer["source"], prefix: readonly (string | number)[] = ["policy"]): PolicyLayer
/// ```
pub fn make_policy_layer(
    _name_1: &serde_json::Value,
    _value_2: Option<&serde_json::Value>,
    _source_3: &serde_json::Value,
    _prefix_4: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makePolicyLayer")
}

/// ```typescript
/// source(path)
/// ```
pub fn make_policy_layer_source(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "source")
}

/// ```typescript
/// pickTeam(located: LocatedPolicy, repository: string, owners: readonly string[]): string | undefined
/// ```
pub fn pick_team(
    _located_1: &serde_json::Value,
    _repository_2: &str,
    _owners_3: &[String],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pickTeam")
}

/// ```typescript
/// callback_86_33(name)
/// ```
pub fn pick_team_callback_86_33(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_33")
}

/// ```typescript
/// callback_87_37(entry)
/// ```
pub fn pick_team_callback_86_33_callback_87_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_37")
}

/// ```typescript
/// callback_89_35(name)
/// ```
pub fn pick_team_callback_89_35(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_35")
}

/// ```typescript
/// callback_90_17(owner)
/// ```
pub fn pick_team_callback_89_35_callback_90_17(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_17")
}

//! Scaffold for `src/what-if/pins.ts`.

const SOURCE: &str = "src/what-if/pins.ts";

/// ```typescript
/// key({ path, line, value }: RuntimePin)
/// ```
pub fn key(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "key")
}

/// ```typescript
/// lineagePin(link: LineageLink, chain: string[]): ObservedPin[]
/// ```
pub fn lineage_pin(
    _link_1: &serde_json::Value,
    _chain_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lineagePin")
}

/// ```typescript
/// observedPins(pins: readonly RuntimePin[], lineage: ImageLineage): ObservedPin[]
/// ```
pub fn observed_pins(
    _pins_1: &[serde_json::Value],
    _lineage_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "observedPins")
}

/// ```typescript
/// callback_34_34(pin)
/// ```
pub fn observed_pins_callback_34_34(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_34")
}

/// ```typescript
/// callback_36_52(link)
/// ```
pub fn observed_pins_callback_36_52(
    _link_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_52")
}

/// ```typescript
/// callback_41_35(a, b)
/// ```
pub fn observed_pins_callback_41_35(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_35")
}

/// ```typescript
/// replaceImage(pin: ObservedPin, target: UpgradeTarget): ProjectedPin
/// ```
pub fn replace_image(
    _pin_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replaceImage")
}

/// ```typescript
/// pinLocation(pin: { path: string; line?: number }): string
/// ```
pub fn pin_location(_pin_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pinLocation")
}

/// ```typescript
/// projectPins(pins: readonly ObservedPin[], target: UpgradeTarget): ProjectedPin[]
/// ```
pub fn project_pins(
    _pins_1: &[serde_json::Value],
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "projectPins")
}

/// ```typescript
/// callback_63_13(pin)
/// ```
pub fn project_pins_callback_63_13(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_13")
}

/// ```typescript
/// callback_64_10({ ambiguous, ...pin })
/// ```
pub fn project_pins_callback_64_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_10")
}

/// ```typescript
/// observedLiteral(pin: ObservedPin): string | undefined
/// ```
pub fn observed_literal(_pin_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "observedLiteral")
}

/// ```typescript
/// pinFindings(pin: RuntimePin, target: UpgradeTarget, findings: readonly Finding[]): Finding[]
/// ```
pub fn pin_findings(
    _pin_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _findings_3: &[crate::types::Finding],
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "pinFindings")
}

/// ```typescript
/// callback_79_26({ location, ruleId })
/// ```
pub fn pin_findings_callback_79_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_26")
}

/// ```typescript
/// replacesFinding(pin: ProjectedPin, finding: Finding, rules: ReadonlyMap<string, RegistryV2Rule>, target: UpgradeTarget): boolean
/// ```
pub fn replaces_finding(
    _pin_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _rules_3: &serde_json::Value,
    _target_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "replacesFinding")
}

/// ```typescript
/// projectedImageRule(pin: ProjectedPin, rules: ImageRules): RegistryV2Rule | undefined
/// ```
pub fn projected_image_rule(
    _pin_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "projectedImageRule")
}

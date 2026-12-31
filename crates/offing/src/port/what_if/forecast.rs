//! Scaffold for `src/what-if/forecast.ts`.

const SOURCE: &str = "src/what-if/forecast.ts";

/// ```typescript
/// identity({ rule, date, path, line }: Deadline): string
/// ```
pub fn identity(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identity")
}

/// ```typescript
/// ordered(entries: readonly Deadline[]): Deadline[]
/// ```
pub fn ordered(_entries_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "ordered")
}

/// ```typescript
/// callback_30_34(entry)
/// ```
pub fn ordered_callback_30_34(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_34")
}

/// ```typescript
/// callback_31_5(a, b)
/// ```
pub fn ordered_callback_31_5(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_5")
}

/// ```typescript
/// deadline(rule: string, date: string | undefined, title: string, location: SourceLocation, source: string | undefined | null, until: string): Deadline[]
/// ```
pub fn deadline(
    _rule_1: &str,
    _date_2: Option<&str>,
    _title_3: &str,
    _location_4: &crate::types::SourceLocation,
    _source_5: Option<&str>,
    _until_6: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "deadline")
}

/// ```typescript
/// observedDeadline(finding: Finding, rules: ReadonlyMap<string, RegistryV2Rule>, until: string): Deadline[]
/// ```
pub fn observed_deadline(
    _finding_1: &crate::types::Finding,
    _rules_2: &serde_json::Value,
    _until_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "observedDeadline")
}

/// ```typescript
/// projectedDeadline(pin: Pin, support: Support, target: UpgradeTarget, images: ImageRules, until: string): Deadline[]
/// ```
pub fn projected_deadline(
    _pin_1: &serde_json::Value,
    _support_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _images_4: &serde_json::Value,
    _until_5: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "projectedDeadline")
}

/// ```typescript
/// supplementalDeadlines(observed: readonly Finding[], pins: readonly ObservedPin[], rules: readonly RegistryV2Rule[]): Deadline[]
/// ```
pub fn supplemental_deadlines(
    _observed_1: &[crate::types::Finding],
    _pins_2: &[serde_json::Value],
    _rules_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "supplementalDeadlines")
}

/// ```typescript
/// callback_98_23(pin)
/// ```
pub fn supplemental_deadlines_callback_98_23(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_23")
}

/// ```typescript
/// callback_104_21({ location, ruleId })
/// ```
pub fn supplemental_deadlines_callback_98_23_callback_104_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_21")
}

/// ```typescript
/// callback_108_15({ id, deadline: date, vers })
/// ```
pub fn supplemental_deadlines_callback_98_23_callback_108_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_15")
}

/// ```typescript
/// callback_109_13(a, b)
/// ```
pub fn supplemental_deadlines_callback_98_23_callback_109_13(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_13")
}

/// ```typescript
/// remainingSupplemental(entries: readonly Deadline[], pins: readonly Pin[], target: UpgradeTarget, rules: ReadonlyMap<string, RegistryV2Rule>): Deadline[]
/// ```
pub fn remaining_supplemental(
    _entries_1: &[serde_json::Value],
    _pins_2: &[serde_json::Value],
    _target_3: &serde_json::Value,
    _rules_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "remainingSupplemental")
}

/// ```typescript
/// callback_120_43({ change })
/// ```
pub fn remaining_supplemental_callback_120_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_43")
}

/// ```typescript
/// callback_121_25(entry)
/// ```
pub fn remaining_supplemental_callback_121_25(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_25")
}

/// ```typescript
/// projectForecast(observed: readonly Finding[], supplemental: readonly Deadline[], pins: readonly Pin[], target: UpgradeTarget, support: Support, rules: ReadonlyMap<string, RegistryV2Rule>, images: ImageRules, today: string, months: number)
/// ```
#[allow(clippy::too_many_arguments)]
pub fn project_forecast(
    _observed_1: &[crate::types::Finding],
    _supplemental_2: &[serde_json::Value],
    _pins_3: &[serde_json::Value],
    _target_4: &serde_json::Value,
    _support_5: &serde_json::Value,
    _rules_6: &serde_json::Value,
    _images_7: &serde_json::Value,
    _today_8: &str,
    _months_9: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "projectForecast")
}

/// ```typescript
/// callback_140_37({ date })
/// ```
pub fn project_forecast_callback_140_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_37")
}

/// ```typescript
/// callback_141_47(finding)
/// ```
pub fn project_forecast_callback_141_47(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_47")
}

/// ```typescript
/// callback_143_18(pin)
/// ```
pub fn project_forecast_callback_143_18(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_18")
}

/// ```typescript
/// callback_145_17(finding)
/// ```
pub fn project_forecast_callback_143_18_callback_145_17(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_17")
}

/// ```typescript
/// callback_146_14({ id })
/// ```
pub fn project_forecast_callback_143_18_callback_146_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_14")
}

/// ```typescript
/// callback_151_15({ id })
/// ```
pub fn project_forecast_callback_151_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_15")
}

/// ```typescript
/// callback_152_16(finding)
/// ```
pub fn project_forecast_callback_152_16(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_16")
}

/// ```typescript
/// callback_154_21(pin)
/// ```
pub fn project_forecast_callback_154_21(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_21")
}

/// ```typescript
/// callback_160_28(entry)
/// ```
pub fn project_forecast_callback_160_28(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_28")
}

/// ```typescript
/// callback_161_29(entry)
/// ```
pub fn project_forecast_callback_161_29(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_29")
}

/// ```typescript
/// callback_162_25(entry)
/// ```
pub fn project_forecast_callback_162_25(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_25")
}

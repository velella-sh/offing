//! Scaffold for `src/forecast.ts`.

const SOURCE: &str = "src/forecast.ts";

/// ```typescript
/// replayScanOptions(asOf: string): ScanOptions
/// ```
pub fn replay_scan_options(_as_of_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replayScanOptions")
}

/// ```typescript
/// npmIdentity(name: string, range: string): string | undefined
/// ```
pub fn npm_identity(_name_1: &str, _range_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "npmIdentity")
}

/// ```typescript
/// noDataInManifest(contents: string, path: string, known: ReadonlySet<string>): UnclassifiedReference[]
/// ```
pub fn no_data_in_manifest(
    _contents_1: &str,
    _path_2: &str,
    _known_3: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::UnclassifiedReference>> {
    crate::stub(SOURCE, "noDataInManifest")
}

/// ```typescript
/// noDataComponents(result: ScanResult, rules: readonly RegistryV2Rule[]): Promise<UnclassifiedReference[]>
/// ```
pub fn no_data_components(
    _result_1: &crate::types::ScanResult,
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::UnclassifiedReference>> {
    crate::stub(SOURCE, "noDataComponents")
}

/// ```typescript
/// callback_73_35(rule)
/// ```
pub fn no_data_components_callback_73_35(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_35")
}

/// ```typescript
/// buildRepositoryForecast(result: ScanResult, months: number, minimum: PredictionConfidence | false = "low"): Promise<RepositoryForecast>
/// ```
pub fn build_repository_forecast(
    _result_1: &crate::types::ScanResult,
    _months_2: f64,
    _minimum_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildRepositoryForecast")
}

/// ```typescript
/// callback_96_38({ confidence })
/// ```
pub fn build_repository_forecast_callback_96_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_38")
}

/// ```typescript
/// repositoryForecastRules(result: ScanResult): Promise<readonly RegistryV2Rule[]>
/// ```
pub fn repository_forecast_rules(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryForecastRules")
}

/// ```typescript
/// callback_104_28({ detector })
/// ```
pub fn repository_forecast_rules_callback_104_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_28")
}

/// ```typescript
/// callback_104_76({ ruleId })
/// ```
pub fn repository_forecast_rules_callback_104_76(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_76")
}

/// ```typescript
/// callback_109_46(rule)
/// ```
pub fn repository_forecast_rules_callback_109_46(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_46")
}

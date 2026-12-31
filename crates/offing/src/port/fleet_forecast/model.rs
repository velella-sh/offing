//! Scaffold for `src/fleet-forecast/model.ts`.

const SOURCE: &str = "src/fleet-forecast/model.ts";

/// ```typescript
/// repositoryKey(host: string, repository: string): string
/// ```
pub fn repository_key(_host_1: &str, _repository_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryKey")
}

/// ```typescript
/// observationKey(host: string, repository: string, observation: ForecastObservation): string
/// ```
pub fn observation_key(
    _host_1: &str,
    _repository_2: &str,
    _observation_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "observationKey")
}

/// ```typescript
/// itemKey(item: ForecastItem): string
/// ```
pub fn item_key(_item_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "itemKey")
}

/// ```typescript
/// order(left: string, right: string): number
/// ```
pub fn order(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "order")
}

/// ```typescript
/// countCoverage(classified: number, noData: number): ForecastCoverage
/// ```
pub fn count_coverage(_classified_1: f64, _no_data_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "countCoverage")
}

/// ```typescript
/// grouped(name: string, today: string, evidence: ForecastCapture, items: ForecastItem[]): ForecastGroup
/// ```
pub fn grouped(
    _name_1: &str,
    _today_2: &str,
    _evidence_3: &serde_json::Value,
    _items_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "grouped")
}

/// ```typescript
/// callback_97_50(months)
/// ```
pub fn grouped_callback_97_50(
    _months_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_50")
}

/// ```typescript
/// callback_99_46({ until })
/// ```
pub fn grouped_callback_99_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_46")
}

/// ```typescript
/// datedItems({ host, repository, evidence }: ForecastRepository): ForecastItem[]
/// ```
pub fn dated_items(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "datedItems")
}

/// ```typescript
/// callback_106_14({ deadline, ...rest })
/// ```
pub fn dated_items_callback_106_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_14")
}

/// ```typescript
/// callback_107_11(left, right)
/// ```
pub fn dated_items_callback_107_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_11")
}

/// ```typescript
/// groupInputs(repositories: readonly ForecastRepository[]): Map<string, GroupInput>
/// ```
pub fn group_inputs(_repositories_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupInputs")
}

/// ```typescript
/// group(owner: string): GroupInput
/// ```
pub fn group_inputs_group(_owner_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "group")
}

/// ```typescript
/// sortedItems(items: ForecastItem[]): ForecastItem[]
/// ```
pub fn sorted_items(_items_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortedItems")
}

/// ```typescript
/// callback_139_21(left, right)
/// ```
pub fn sorted_items_callback_139_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_21")
}

/// ```typescript
/// buildFleetForecast(repositories: readonly ForecastRepository[], today: string): FleetForecast
/// ```
pub fn build_fleet_forecast(
    _repositories_1: &[serde_json::Value],
    _today_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildFleetForecast")
}

/// ```typescript
/// callback_145_41(left, right)
/// ```
pub fn build_fleet_forecast_callback_145_41(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_41")
}

/// ```typescript
/// callback_149_11([left], [right])
/// ```
pub fn build_fleet_forecast_callback_149_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_11")
}

/// ```typescript
/// callback_150_10([name, { evidence, items }])
/// ```
pub fn build_fleet_forecast_callback_150_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_10")
}

/// ```typescript
/// callback_151_39(repository)
/// ```
pub fn build_fleet_forecast_callback_151_39(
    _repository_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_39")
}

/// ```typescript
/// callback_162_25(count, group)
/// ```
pub fn build_fleet_forecast_callback_162_25(
    _count_1: &serde_json::Value,
    _group_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_25")
}

/// ```typescript
/// callback_163_25(count, group)
/// ```
pub fn build_fleet_forecast_callback_163_25(
    _count_1: &serde_json::Value,
    _group_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_25")
}

/// ```typescript
/// callback_165_38({ host, repository, evidence })
/// ```
pub fn build_fleet_forecast_callback_165_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_38")
}

/// ```typescript
/// bucketIndex(forecast: FleetForecast): Map<string, { months: number; item: ForecastItem }>
/// ```
pub fn bucket_index(_forecast_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "bucketIndex")
}

/// ```typescript
/// compareFleetForecast(previous: FleetForecast, current: FleetForecast, observations: readonly ForecastRepository[]): FleetForecastChanges
/// ```
pub fn compare_fleet_forecast(
    _previous_1: &serde_json::Value,
    _current_2: &serde_json::Value,
    _observations_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareFleetForecast")
}

/// ```typescript
/// callback_200_39(finding)
/// ```
pub fn compare_fleet_forecast_callback_200_39(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_39")
}

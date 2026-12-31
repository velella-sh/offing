//! Scaffold for `src/fleet-forecast/render.ts`.

const SOURCE: &str = "src/fleet-forecast/render.ts";

/// ```typescript
/// coverageText(coverage: ForecastCoverage): string
/// ```
pub fn coverage_text(_coverage_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "coverageText")
}

/// ```typescript
/// describeItem(item: ForecastItem): string
/// ```
pub fn describe_item(_item_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describeItem")
}

/// ```typescript
/// groupText(group: ForecastGroup, host?: string): string[]
/// ```
pub fn group_text(
    _group_1: &serde_json::Value,
    _host_2: Option<&str>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "groupText")
}

/// ```typescript
/// callback_26_30({ months, items }, index)
/// ```
pub fn group_text_callback_26_30(
    _binding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_30")
}

/// ```typescript
/// callback_28_20(item)
/// ```
pub fn group_text_callback_26_30_callback_28_20(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_20")
}

/// ```typescript
/// renderFleetForecastText(forecast: FleetForecast, by: FleetForecastGrouping): string
/// ```
pub fn render_fleet_forecast_text(
    _forecast_1: &serde_json::Value,
    _by_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFleetForecastText")
}

/// ```typescript
/// callback_36_34(group)
/// ```
pub fn render_fleet_forecast_text_callback_36_34(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_34")
}

/// ```typescript
/// callback_37_39(group)
/// ```
pub fn render_fleet_forecast_text_callback_37_39(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_39")
}

/// ```typescript
/// callback_47_64(item)
/// ```
pub fn render_fleet_forecast_text_callback_47_64(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_64")
}

/// ```typescript
/// renderFleetForecastCard(forecast: FleetForecast, theme: CardTheme): string
/// ```
pub fn render_fleet_forecast_card(
    _forecast_1: &serde_json::Value,
    _theme_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFleetForecastCard")
}

/// ```typescript
/// callback_58_60(months)
/// ```
pub fn render_fleet_forecast_card_callback_58_60(
    _months_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_60")
}

/// ```typescript
/// callback_66_41({ name })
/// ```
pub fn render_fleet_forecast_card_callback_66_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_41")
}

/// ```typescript
/// callback_77_25(months, index)
/// ```
pub fn render_fleet_forecast_card_callback_77_25(
    _months_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_25")
}

/// ```typescript
/// ownerId(owner: string): string
/// ```
pub fn owner_id(_owner_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ownerId")
}

/// ```typescript
/// ownerFile(owner: string, suffix: "ics" | "md"): string
/// ```
pub fn owner_file(_owner_1: &str, _suffix_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ownerFile")
}

/// ```typescript
/// calendarDeadlines(group: ForecastGroup): CalendarDeadline[]
/// ```
pub fn calendar_deadlines(
    _group_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "calendarDeadlines")
}

/// ```typescript
/// callback_113_26([date, items])
/// ```
pub fn calendar_deadlines_callback_113_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_26")
}

/// ```typescript
/// renderFleetCalendars(forecast: FleetForecast): Map<string, string>
/// ```
pub fn render_fleet_calendars(
    _forecast_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renderFleetCalendars")
}

/// ```typescript
/// callback_123_26(group)
/// ```
pub fn render_fleet_calendars_callback_123_26(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_26")
}

/// ```typescript
/// markdown(value: string): string
/// ```
pub fn markdown(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "markdown")
}

/// ```typescript
/// digestText(forecast: FleetForecast, owner: string): string
/// ```
pub fn digest_text(_forecast_1: &serde_json::Value, _owner_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digestText")
}

/// ```typescript
/// callback_135_39({ name })
/// ```
pub fn digest_text_callback_135_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_39")
}

/// ```typescript
/// callback_141_71(item)
/// ```
pub fn digest_text_callback_141_71(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_71")
}

/// ```typescript
/// callback_146_55(item)
/// ```
pub fn digest_text_callback_146_55(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_55")
}

/// ```typescript
/// callback_151_25(item)
/// ```
pub fn digest_text_callback_151_25(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_25")
}

/// ```typescript
/// renderFleetDigests(forecast: FleetForecast): Map<string, string>
/// ```
pub fn render_fleet_digests(
    _forecast_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renderFleetDigests")
}

/// ```typescript
/// callback_159_47({ name })
/// ```
pub fn render_fleet_digests_callback_159_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_47")
}

/// ```typescript
/// callback_161_41(owner)
/// ```
pub fn render_fleet_digests_callback_161_41(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_41")
}

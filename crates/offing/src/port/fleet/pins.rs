//! Scaffold for `src/fleet/pins.ts`.

const SOURCE: &str = "src/fleet/pins.ts";

/// ```typescript
/// parseFleetPins(lines: readonly string[]): FleetPin[]
/// ```
pub fn parse_fleet_pins(_lines_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseFleetPins")
}

/// ```typescript
/// callback_14_20(line)
/// ```
pub fn parse_fleet_pins_callback_14_20(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_20")
}

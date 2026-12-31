//! Scaffold for `src/forecast-tool/data.ts`.

const SOURCE: &str = "src/forecast-tool/data.ts";

/// ```typescript
/// base64(value: string): Uint8Array<ArrayBuffer>
/// ```
pub fn base64(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "base64")
}

/// ```typescript
/// callback_35_39(character)
/// ```
pub fn base64_callback_35_39(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_39")
}

/// ```typescript
/// parseActionVersions(value: unknown): ActionVersions
/// ```
pub fn parse_action_versions(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseActionVersions")
}

/// ```typescript
/// callback_42_33([action, versions])
/// ```
pub fn parse_action_versions_callback_42_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_33")
}

/// ```typescript
/// callback_44_50([sha, version]): [string, string]
/// ```
pub fn parse_action_versions_callback_42_33_callback_44_50(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_50")
}

/// ```typescript
/// verifyBundle(bytes: ArrayBuffer | Uint8Array<ArrayBuffer>, release: ForecastSignature): Promise<ForecastData>
/// ```
pub fn verify_bundle(
    _bytes_1: &serde_json::Value,
    _release_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyBundle")
}

/// ```typescript
/// callback_78_81(name)
/// ```
pub fn verify_bundle_callback_78_81(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_81")
}

/// ```typescript
/// loadForecastData(read: (name: string) => Promise<Uint8Array>, release = forecastDataRelease, signal?: AbortSignal): Promise<ForecastData>
/// ```
pub fn load_forecast_data(
    _read_1: &serde_json::Value,
    _release_2: Option<&serde_json::Value>,
    _signal_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadForecastData")
}

//! Scaffold for `src/fleet/http.ts`.

const SOURCE: &str = "src/fleet/http.ts";

/// ```typescript
/// fleetRateLimitDelay(response: Response, now = Date.now()): number | undefined
/// ```
pub fn fleet_rate_limit_delay(
    _response_1: &serde_json::Value,
    _now_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "fleetRateLimitDelay")
}

/// ```typescript
/// fleetClient(headers: Readonly<Record<string, string>>, denied: string, { request = fetch, wait = setTimeout }: ClientOptions = {})
/// ```
pub fn fleet_client(
    _headers_1: &serde_json::Value,
    _denied_2: &str,
    _binding_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetClient")
}

/// ```typescript
/// callback_32_10(url: URL, redirect: RequestRedirect = "error"): Promise<Response>
/// ```
pub fn fleet_client_callback_32_10(
    _url_1: &serde_json::Value,
    _redirect_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_10")
}

/// ```typescript
/// callback_37_110()
/// ```
pub fn fleet_client_callback_32_10_callback_37_110() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_110")
}

/// ```typescript
/// callback_41_43()
/// ```
pub fn fleet_client_callback_32_10_callback_41_43() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_43")
}

/// ```typescript
/// fleetJson(response: Response): Promise<unknown>
/// ```
pub fn fleet_json(_response_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetJson")
}

/// ```typescript
/// callback_55_32()
/// ```
pub fn fleet_json_callback_55_32() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_32")
}

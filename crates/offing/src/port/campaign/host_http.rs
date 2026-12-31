//! Scaffold for `src/campaign/host-http.ts`.

const SOURCE: &str = "src/campaign/host-http.ts";

/// ```typescript
/// readJson(response: Response): Promise<unknown>
/// ```
pub fn read_json(_response_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJson")
}

/// ```typescript
/// campaignHttp(base: URL, authorization: Record<string, string>, { request = fetch, wait = setTimeout, now = Date.now }: HostHttpOptions)
/// ```
pub fn campaign_http(
    _base_1: &serde_json::Value,
    _authorization_2: &serde_json::Value,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "campaignHttp")
}

/// ```typescript
/// callback_43_10(endpoint: string, options: { method?: string; body?: object; absent?: boolean; unavailable?: boolean } = {})
/// ```
pub fn campaign_http_callback_43_10(
    _endpoint_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_10")
}

/// ```typescript
/// callback_59_16()
/// ```
pub fn campaign_http_callback_43_10_callback_59_16() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_16")
}

/// ```typescript
/// callback_63_43()
/// ```
pub fn campaign_http_callback_43_10_callback_63_43() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_43")
}

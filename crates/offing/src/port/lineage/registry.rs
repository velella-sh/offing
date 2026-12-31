//! Scaffold for `src/lineage/registry.ts`.

const SOURCE: &str = "src/lineage/registry.ts";

/// ```typescript
/// record(value: unknown): value is Record<string, unknown>
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// json(response: Response): Promise<unknown>
/// ```
pub fn json(_response_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "json")
}

/// ```typescript
/// callback_46_33()
/// ```
pub fn json_callback_46_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_33")
}

/// ```typescript
/// addTag(result: Tags, repository: string, name: string, digest: string): void
/// ```
pub fn add_tag(
    _result_1: &serde_json::Value,
    _repository_2: &str,
    _name_3: &str,
    _digest_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addTag")
}

/// ```typescript
/// hubTags(repository: string, request: Client): Promise<Tags>
/// ```
pub fn hub_tags(
    _repository_1: &str,
    _request_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "hubTags")
}

/// ```typescript
/// ghcrToken(repository: string, request: Client): Promise<string>
/// ```
pub fn ghcr_token(
    _repository_1: &str,
    _request_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ghcrToken")
}

/// ```typescript
/// ghcrTags(repository: string, request: Client): Promise<Tags>
/// ```
pub fn ghcr_tags(
    _repository_1: &str,
    _request_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ghcrTags")
}

/// ```typescript
/// eligible(image: ImageReference | undefined): image is ImageReference
/// ```
pub fn eligible(_image_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "eligible")
}

/// ```typescript
/// scanRegistries(result: ImageLineage): Map<string, ImageReference>
/// ```
pub fn scan_registries(_result_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanRegistries")
}

/// ```typescript
/// resolveLineageDigests(result: ImageLineage, fetchRegistry: typeof fetch = fetch): Promise<Map<string, DigestTags>>
/// ```
pub fn resolve_lineage_digests(
    _result_1: &serde_json::Value,
    _fetch_registry_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveLineageDigests")
}

/// ```typescript
/// request(url, init)
/// ```
pub fn resolve_lineage_digests_request(
    _url_1: &serde_json::Value,
    _init_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "request")
}

/// ```typescript
/// callback_144_73()
/// ```
pub fn resolve_lineage_digests_callback_144_73() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_73")
}

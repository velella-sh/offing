//! Port of `src/lineage/registry.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::detectors::container::image_lifecycle::{ImageReference, image_reference};
use crate::port::lineage::index::{DigestTags, ImageLineage, digest_key};
use crate::port::required::{CoreResult, JsError};

const HUB: &str = "https://hub.docker.com";
const GHCR: &str = "https://ghcr.io";
pub const REQUEST_TIMEOUT_MS: u64 = 5_000;
pub const TOTAL_TIMEOUT_MS: u64 = 20_000;
pub const MAXIMUM_BODY: usize = 2 * 1024 * 1024;
const MAXIMUM_HUB_PAGES: usize = 10;
const MAXIMUM_GHCR_TAGS: usize = 128;
const MAXIMUM_REPOSITORIES: usize = 8;
const ACCEPT_MANIFEST: &str = "application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.docker.distribution.manifest.v2+json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedirectPolicy {
    Error,
    Follow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryRequest {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub redirect: RedirectPolicy,
    pub timeout_ms: u64,
    pub maximum_body_bytes: usize,
}

impl RegistryRequest {
    pub fn new(url: impl Into<String>, method: &str, headers: HashMap<String, String>) -> Self {
        Self {
            url: url.into(),
            method: method.to_owned(),
            headers,
            redirect: RedirectPolicy::Error,
            timeout_ms: REQUEST_TIMEOUT_MS,
            maximum_body_bytes: MAXIMUM_BODY,
        }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new(url, "GET", HashMap::new())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryResponse {
    pub ok: bool,
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
}

impl RegistryResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// Monotonic milliseconds used by the lookup loop and by tests with a controlled clock.
pub trait RegistryClock {
    fn now_ms(&mut self) -> u64;
}

struct RealClock {
    start: std::time::Instant,
}

impl RealClock {
    fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }
}

impl RegistryClock for RealClock {
    fn now_ms(&mut self) -> u64 {
        self.start.elapsed().as_millis().min(u64::MAX as u128) as u64
    }
}

/// The HTTP boundary injected by the caller. Implementations must match the baseline fetch policy:
/// - honor `request.redirect == RedirectPolicy::Error` by rejecting redirects instead of following them, so GHCR
///   authorization is never forwarded;
/// - abort each request when `request.timeout_ms` expires (at most 5 seconds, or the remaining overall budget);
/// - stop reading and return `Err("Registry response exceeds the limit.")` as soon as the streamed body exceeds
///   `request.maximum_body_bytes` (2 MiB), without buffering the rest, so memory stays bounded.
///
/// The caller enforces the 20 second overall budget by not starting a new repository or request after it expires.
pub trait RegistryClient {
    fn request(&mut self, request: &RegistryRequest) -> Result<RegistryResponse, String>;
}

struct RegistrySession<'a> {
    client: &'a mut dyn RegistryClient,
    clock: &'a mut dyn RegistryClock,
    started_ms: u64,
}

impl RegistrySession<'_> {
    fn elapsed_ms(&mut self) -> u64 {
        self.clock.now_ms().saturating_sub(self.started_ms)
    }

    fn aborted(&mut self) -> bool {
        self.elapsed_ms() >= TOTAL_TIMEOUT_MS
    }

    fn request(&mut self, mut request: RegistryRequest) -> Result<RegistryResponse, String> {
        let elapsed = self.elapsed_ms();
        if elapsed >= TOTAL_TIMEOUT_MS {
            return Err("Registry request timed out.".into());
        }
        request.redirect = RedirectPolicy::Error;
        request.timeout_ms = REQUEST_TIMEOUT_MS.min(TOTAL_TIMEOUT_MS - elapsed);
        request.maximum_body_bytes = MAXIMUM_BODY;
        self.client.request(&request)
    }
}

#[derive(Clone, Debug, Default)]
struct Tags {
    tags: HashMap<String, Vec<String>>,
    complete: bool,
}

fn parse_json(response: &RegistryResponse) -> Result<Value, String> {
    if !response.ok || response.body.is_none() {
        return Err("Registry request failed.".into());
    }
    let body = response.body.as_ref().unwrap();
    if body.len() > MAXIMUM_BODY {
        return Err("Registry response exceeds the limit.".into());
    }
    serde_json::from_slice(body).map_err(|_| "Registry request failed.".into())
}

fn add_tag(result: &mut Tags, repository: &str, name: &str, digest: &str) {
    let Some(parsed) = image_reference(&format!("{repository}:{name}@{digest}")) else {
        return;
    };
    if parsed.tag.as_deref() != Some(name) || parsed.digest.as_deref() != Some(digest) {
        return;
    }
    let entry = result.tags.entry(digest.to_owned()).or_default();
    if !entry.iter().any(|existing| existing == name) {
        entry.push(name.to_owned());
    }
}

fn hub_tags(repository: &str, session: &mut RegistrySession<'_>) -> Result<Tags, String> {
    let mut result = Tags::default();
    let parts: Vec<&str> = repository.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Ok(result);
    }
    let namespace = parts[0];
    let name = parts[1];
    for page in 1..=MAXIMUM_HUB_PAGES {
        let request = RegistryRequest::get(format!(
            "{HUB}/v2/namespaces/{namespace}/repositories/{name}/tags?page_size=100&page={page}"
        ));
        let response = session.request(request)?;
        let body = parse_json(&response)?;
        let Some(results) = body.get("results").and_then(Value::as_array) else {
            return Ok(result);
        };
        for entry in results {
            if let (Some(name), Some(digest)) = (
                entry.get("name").and_then(Value::as_str),
                entry.get("digest").and_then(Value::as_str),
            ) {
                add_tag(&mut result, repository, name, digest);
            }
        }
        match body.get("next") {
            Some(Value::Null) => {
                result.complete = true;
                return Ok(result);
            }
            Some(Value::String(_)) => {}
            _ => return Ok(result),
        }
    }
    Ok(result)
}

static TOKEN_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9._~+/=-]{1,4096}$").unwrap());

fn encode_scope(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn ghcr_token(repository: &str, session: &mut RegistrySession<'_>) -> Result<String, String> {
    let scope = encode_scope(&format!("repository:{repository}:pull"));
    let request = RegistryRequest::get(format!("{GHCR}/token?service=ghcr.io&scope={scope}"));
    let response = session.request(request)?;
    let token = parse_json(&response)?;
    let Some(token) = token.get("token").and_then(Value::as_str) else {
        return Err("Registry token unavailable.".into());
    };
    if !TOKEN_PATTERN.is_match(token) {
        return Err("Registry token unavailable.".into());
    }
    Ok(token.to_owned())
}

fn ghcr_tags(repository: &str, session: &mut RegistrySession<'_>) -> Result<Tags, String> {
    let mut result = Tags::default();
    let token = ghcr_token(repository, session)?;
    let mut headers = HashMap::new();
    headers.insert("Authorization".to_owned(), format!("Bearer {token}"));
    headers.insert("Accept".to_owned(), ACCEPT_MANIFEST.to_owned());
    let request = RegistryRequest::new(
        format!("{GHCR}/v2/{repository}/tags/list?n={MAXIMUM_GHCR_TAGS}"),
        "GET",
        headers.clone(),
    );
    let response = session.request(request)?;
    let body = parse_json(&response)?;
    let Some(tags) = body.get("tags").and_then(Value::as_array) else {
        return Ok(result);
    };
    let mut complete = response.header("link").is_none() && tags.len() <= MAXIMUM_GHCR_TAGS;
    for tag in tags.iter().take(MAXIMUM_GHCR_TAGS) {
        let Some(tag) = tag.as_str() else {
            continue;
        };
        let parsed = image_reference(&format!("ghcr.io/{repository}:{tag}"));
        if parsed.as_ref().and_then(|image| image.tag.as_deref()) != Some(tag) {
            continue;
        }
        let manifest_request = RegistryRequest::new(
            format!("{GHCR}/v2/{repository}/manifests/{tag}"),
            "HEAD",
            headers.clone(),
        );
        let manifest = session.request(manifest_request)?;
        let digest = manifest.header("docker-content-digest").map(str::to_owned);
        if manifest.ok
            && let Some(digest) = digest
        {
            add_tag(&mut result, repository, tag, &digest);
        } else {
            complete = false;
        }
    }
    result.complete = complete;
    Ok(result)
}

fn eligible(image: Option<&ImageReference>) -> Option<&ImageReference> {
    let image = image?;
    if image.digest.is_some()
        && image.tag.is_none()
        && matches!(image.registry.as_str(), "docker.io" | "ghcr.io")
    {
        Some(image)
    } else {
        None
    }
}

fn scan_registries(result: &ImageLineage) -> IndexMap<String, ImageReference> {
    let mut unique = IndexMap::new();
    for chain in &result.chains {
        for link in &chain.links {
            if link.digest.is_none() {
                continue;
            }
            let value = link
                .resolved_reference
                .as_deref()
                .unwrap_or(&link.reference);
            let parsed = image_reference(value);
            if let Some(image) = eligible(parsed.as_ref()) {
                unique.insert(digest_key(image), image.clone());
            }
        }
    }
    unique
}

/// A bounded lookup over public HTTPS endpoints, with a shared in-memory listing for each repository.
pub fn resolve_lineage_digests(
    result: &ImageLineage,
    client: &mut dyn RegistryClient,
) -> CoreResult<IndexMap<String, DigestTags>> {
    let mut clock = RealClock::new();
    resolve_lineage_digests_with_clock(result, client, &mut clock)
}

/// The same lookup with an explicit monotonic clock, so timeout boundaries are testable.
pub fn resolve_lineage_digests_with_clock(
    result: &ImageLineage,
    client: &mut dyn RegistryClient,
    clock: &mut dyn RegistryClock,
) -> CoreResult<IndexMap<String, DigestTags>> {
    let started_ms = clock.now_ms();
    let mut session = RegistrySession {
        client,
        clock,
        started_ms,
    };
    let mut cache: HashMap<String, Tags> = HashMap::new();
    let mut output = IndexMap::new();
    for (key, image) in scan_registries(result) {
        let repository = format!("{}/{}", image.registry, image.repository);
        if !cache.contains_key(&repository) {
            if cache.len() >= MAXIMUM_REPOSITORIES {
                break;
            }
            if session.aborted() {
                break;
            }
            let listing = if image.registry == "docker.io" {
                hub_tags(&image.repository, &mut session)
            } else {
                ghcr_tags(&image.repository, &mut session)
            }
            .unwrap_or_default();
            cache.insert(repository.clone(), listing);
        }
        let listing = cache.get(&repository).unwrap();
        let tags = image
            .digest
            .as_ref()
            .and_then(|digest| listing.tags.get(digest));
        if let Some(tags) = tags {
            let mut sorted = tags.clone();
            sorted.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
            output.insert(
                key,
                DigestTags {
                    tags: sorted,
                    complete: listing.complete,
                },
            );
        }
    }
    let _ = JsError::error("");
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_json_rejects_redirects_and_oversized_bodies() {
        let oversized = RegistryResponse {
            ok: true,
            status: 200,
            headers: HashMap::new(),
            body: Some(vec![b' '; MAXIMUM_BODY + 1]),
        };
        assert_eq!(
            parse_json(&oversized).unwrap_err(),
            "Registry response exceeds the limit."
        );
        let redirected = RegistryResponse {
            ok: false,
            status: 302,
            headers: HashMap::new(),
            body: None,
        };
        assert_eq!(
            parse_json(&redirected).unwrap_err(),
            "Registry request failed."
        );
    }
}

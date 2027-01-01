//! Port of `src/campaign/host-http.ts`.

use std::sync::{Arc, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::port::campaign::document::invalid_campaign;
use crate::port::fleet::http::{HttpResponse, WaitFn, fleet_rate_limit_delay};
use crate::port::required::{CoreResult, JsError};

pub const MAX_RESPONSE: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignRequest {
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

pub type CampaignTransport =
    dyn Fn(&str, &CampaignRequest) -> Result<HttpResponse, String> + Send + Sync;
pub type NowFn = dyn Fn() -> f64 + Send + Sync;

#[derive(Clone, Default)]
pub struct HostHttpOptions {
    pub request: Option<Arc<CampaignTransport>>,
    pub wait: Option<Arc<WaitFn>>,
    pub now: Option<Arc<NowFn>>,
}

#[derive(Clone, Debug, Default)]
pub struct RequestOptions {
    pub method: Option<String>,
    pub body: Option<Value>,
    pub absent: bool,
    pub unavailable: bool,
}

pub(crate) fn system_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as f64)
        .unwrap_or(0.0)
}

fn default_wait(millis: f64) {
    let millis = if millis.is_finite() && millis > 0.0 {
        millis
    } else {
        0.0
    };
    std::thread::sleep(Duration::from_secs_f64(millis / 1000.0));
}

fn default_transport() -> Arc<CampaignTransport> {
    #[cfg(feature = "network")]
    {
        Arc::new(|url, request| {
            use std::io::Read;

            let config = ureq::config::Config::builder()
                .http_status_as_error(false)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(30)))
                .build();
            let agent: ureq::Agent = config.into();
            let method = ureq::http::Method::from_bytes(request.method.as_bytes())
                .map_err(|error| error.to_string())?;
            let mut builder = ureq::http::Request::builder().method(method).uri(url);
            for (name, value) in &request.headers {
                builder = builder.header(name.as_str(), value.as_str());
            }
            let response = match &request.body {
                Some(body) => {
                    let built = builder
                        .body(body.as_bytes().to_vec())
                        .map_err(|error| error.to_string())?;
                    agent.run(built)
                }
                None => {
                    let built = builder.body(()).map_err(|error| error.to_string())?;
                    agent.run(built)
                }
            }
            .map_err(|error| error.to_string())?;
            let status = response.status().as_u16();
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                return Err("redirect rejected".to_owned());
            }
            let mut output = HttpResponse::new(status);
            for (name, value) in response.headers() {
                if let Ok(text) = value.to_str() {
                    output = output.header(name.as_str(), text);
                }
            }
            let mut body = Vec::new();
            let mut reader = response.into_body().into_reader();
            let limit = (MAX_RESPONSE + 1) as u64;
            {
                let mut handle = (&mut reader).take(limit);
                handle
                    .read_to_end(&mut body)
                    .map_err(|error| error.to_string())?;
            }
            // Anything larger than the limit only needs its size to fail JSON reading.
            if body.len() as u64 == limit {
                let mut extra = [0u8; 1];
                if matches!(reader.read(&mut extra), Ok(1)) {
                    body.resize(MAX_RESPONSE + 1, 0);
                }
            }
            Ok(output.body(body))
        })
    }
    #[cfg(not(feature = "network"))]
    {
        Arc::new(|_, _| Err("network feature is disabled".to_owned()))
    }
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// ```typescript
/// readJson(response: Response): Promise<unknown>
/// ```
pub fn read_json(response: &HttpResponse) -> CoreResult<Value> {
    let bytes = response.body.as_deref().unwrap_or(&[]);
    if bytes.len() > MAX_RESPONSE {
        return Err(invalid_campaign(
            "Campaign host response exceeded the size limit.",
        ));
    }
    let text = String::from_utf8_lossy(bytes);
    velella_ebb::validate::js::parse(&text)
        .map_err(|_| invalid_campaign("Campaign host returned unreadable JSON."))
}

struct PreparedRequest {
    url: String,
    request: CampaignRequest,
    absent: bool,
    unavailable: bool,
}

#[derive(Clone)]
pub struct CampaignHttp {
    base: url::Url,
    authorization: Vec<(String, String)>,
    transport: Arc<CampaignTransport>,
    wait: Arc<WaitFn>,
    now: Arc<NowFn>,
}

impl CampaignHttp {
    pub fn new(
        base: &str,
        authorization: Vec<(String, String)>,
        options: HostHttpOptions,
    ) -> CoreResult<Self> {
        let base = url::Url::parse(base).map_err(|_| JsError::type_error("Invalid URL"))?;
        Ok(Self {
            base,
            authorization,
            transport: options.request.unwrap_or_else(default_transport),
            wait: options.wait.unwrap_or_else(|| Arc::new(default_wait)),
            now: options.now.unwrap_or_else(|| Arc::new(system_now)),
        })
    }

    pub fn base_href(&self) -> &str {
        self.base.as_str()
    }

    fn prepare(&self, endpoint: &str, options: RequestOptions) -> CoreResult<PreparedRequest> {
        let url = self
            .base
            .join(endpoint)
            .map_err(|_| JsError::type_error("Invalid URL"))?;
        if url.origin() != self.base.origin() || !url.path().starts_with(self.base.path()) {
            return Err(invalid_campaign("Campaign request left its approved API."));
        }
        let method = options.method.unwrap_or_else(|| "GET".to_owned());
        let has_body = options.body.as_ref().is_some_and(js_truthy);
        let body = if has_body {
            Some(velella_ebb::validate::js::stringify(
                options.body.as_ref().unwrap(),
                0,
            ))
        } else {
            None
        };
        let mut headers = self.authorization.clone();
        headers.push(("accept".to_owned(), "application/json".to_owned()));
        if has_body {
            headers.push(("content-type".to_owned(), "application/json".to_owned()));
        }
        Ok(PreparedRequest {
            url: url.as_str().to_owned(),
            request: CampaignRequest {
                method,
                headers,
                body,
            },
            absent: options.absent,
            unavailable: options.unavailable,
        })
    }

    fn finish(
        &self,
        prepared: &PreparedRequest,
        first: Result<HttpResponse, String>,
    ) -> CoreResult<Option<Value>> {
        let mut retry = 0u32;
        let mut pending = first;
        loop {
            let response = pending.map_err(|_| {
                invalid_campaign(
                    "Campaign host could not be reached. Rerun to reconcile recorded work.",
                )
            })?;
            if response.is_ok() {
                return read_json(&response).map(Some);
            }
            if prepared.absent && response.status == 404 {
                return Ok(None);
            }
            let delay = fleet_rate_limit_delay(&response, Some((self.now)()));
            if let Some(delay) = delay {
                if delay > 120_000.0 || retry >= 2 {
                    return Err(invalid_campaign(
                        "Campaign host rate limit reached. Retry later.",
                    ));
                }
                (self.wait)(delay.max(100.0));
                retry += 1;
                pending = (self.transport)(&prepared.url, &prepared.request);
                continue;
            }
            if prepared.unavailable && matches!(response.status, 403 | 404) {
                return Ok(None);
            }
            return Err(invalid_campaign(format!(
                "Campaign host returned HTTP {}. Rerun after checking permissions and pins.",
                response.status
            )));
        }
    }

    pub fn request(&self, endpoint: &str, options: RequestOptions) -> CoreResult<Option<Value>> {
        let prepared = self.prepare(endpoint, options)?;
        let first = (self.transport)(&prepared.url, &prepared.request);
        self.finish(&prepared, first)
    }

    /// Starts every request before handling its response, matching
    /// `Promise.all([http(...), ...])` in the baseline.
    pub fn request_all(
        &self,
        endpoints: &[(String, RequestOptions)],
    ) -> CoreResult<Vec<Option<Value>>> {
        let mut prepared = Vec::with_capacity(endpoints.len());
        let mut first_errors = Vec::new();
        for (index, (endpoint, options)) in endpoints.iter().enumerate() {
            match self.prepare(endpoint, options.clone()) {
                Ok(prepared_request) => {
                    let first = (self.transport)(&prepared_request.url, &prepared_request.request);
                    prepared.push((index, prepared_request, first));
                }
                Err(error) => {
                    if first_errors.is_empty() {
                        first_errors.push(error);
                    }
                }
            }
        }
        if !first_errors.is_empty() {
            return Err(first_errors.remove(0));
        }
        let (sender, receiver) = mpsc::channel();
        let total = prepared.len();
        for (index, prepared_request, first) in prepared {
            let sender = sender.clone();
            let http = self.clone();
            std::thread::spawn(move || {
                let result = http.finish(&prepared_request, first);
                let _ = sender.send((index, result));
            });
        }
        let mut values: Vec<Option<Value>> = vec![None; total];
        let mut received = 0usize;
        while received < total {
            let (index, result) = receiver
                .recv()
                .map_err(|_| JsError::error("campaign request worker stopped"))?;
            let value = result?;
            values[index] = value;
            received += 1;
        }
        Ok(values)
    }
    pub fn get(&self, endpoint: &str) -> CoreResult<Option<Value>> {
        self.request(endpoint, RequestOptions::default())
    }
}

/// ```typescript
/// campaignHttp(base: URL, authorization: Record<string, string>, { request = fetch, wait = setTimeout, now = Date.now }: HostHttpOptions)
/// ```
pub fn campaign_http(
    base: &str,
    authorization: Vec<(String, String)>,
    options: HostHttpOptions,
) -> CoreResult<CampaignHttp> {
    CampaignHttp::new(base, authorization, options)
}

/// JavaScript's `encodeURIComponent`.
pub(crate) fn encode_uri_component(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        let keep = byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(byte);
        if keep {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde_json::json;

    use super::*;

    fn response(status: u16, body: &str) -> HttpResponse {
        HttpResponse::new(status).body(body.as_bytes().to_vec())
    }

    #[test]
    fn read_json_enforces_response_size_and_reports_invalid_json() {
        let too_large = "x".repeat(MAX_RESPONSE + 1);
        let error = read_json(&response(200, &too_large)).unwrap_err();
        assert_eq!(
            error.message,
            "Campaign host response exceeded the size limit."
        );
        let error = read_json(&response(200, "not json")).unwrap_err();
        assert_eq!(error.message, "Campaign host returned unreadable JSON.");
        assert_eq!(
            read_json(&response(200, "{\"ok\":true}")).unwrap(),
            json!({"ok": true})
        );
    }

    #[test]
    fn request_rejects_origins_outside_the_approved_api() {
        let http = CampaignHttp::new(
            "https://api.example.test/api/v4/",
            Vec::new(),
            HostHttpOptions::default(),
        )
        .unwrap();
        let error = http
            .get("https://other.example.test/api/v4/user")
            .unwrap_err();
        assert_eq!(error.message, "Campaign request left its approved API.");
        let error = http.get("/outside").unwrap_err();
        assert_eq!(error.message, "Campaign request left its approved API.");
    }

    #[test]
    fn request_retries_rate_limits_with_floor_wait_and_tracks_headers() {
        let seen = Arc::new(Mutex::new(Vec::<CampaignRequest>::new()));
        let requests = seen.clone();
        let waits = Arc::new(Mutex::new(Vec::<f64>::new()));
        let recorded_waits = waits.clone();
        let attempts = Arc::new(Mutex::new(0u32));
        let counter = attempts.clone();
        let transport: Arc<CampaignTransport> = Arc::new(move |url, request| {
            assert_eq!(url, "https://api.example.test/repos/o/n/pulls?state=all");
            requests.lock().unwrap().push(request.clone());
            let mut attempt = counter.lock().unwrap();
            *attempt += 1;
            if *attempt == 1 {
                return Ok(response(429, "limited").header("retry-after", "0"));
            }
            Ok(response(200, "{\"number\":7}"))
        });
        let http = CampaignHttp::new(
            "https://api.example.test/",
            vec![("authorization".into(), "Bearer token".into())],
            HostHttpOptions {
                request: Some(transport),
                wait: Some(Arc::new(move |ms| recorded_waits.lock().unwrap().push(ms))),
                now: Some(Arc::new(|| 1000.0)),
            },
        )
        .unwrap();
        let value = http
            .request(
                "repos/o/n/pulls?state=all",
                RequestOptions {
                    method: Some("POST".into()),
                    body: Some(json!({"b": 1, "a": 2})),
                    ..Default::default()
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(value, json!({"number": 7}));
        assert_eq!(*waits.lock().unwrap(), vec![100.0]);
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0].body.as_deref(), Some("{\"b\":1,\"a\":2}"));
        assert!(
            seen[0]
                .headers
                .contains(&("content-type".into(), "application/json".into()))
        );
        assert!(
            seen[0]
                .headers
                .contains(&("accept".into(), "application/json".into()))
        );
    }

    #[test]
    fn request_maps_absences_unavailable_and_retry_exhaustion() {
        let transport: Arc<CampaignTransport> = Arc::new(|_, _| Ok(response(404, "{}")));
        let http = CampaignHttp::new(
            "https://api.example.test/",
            Vec::new(),
            HostHttpOptions {
                request: Some(transport),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            http.request(
                "missing",
                RequestOptions {
                    absent: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .is_none()
        );
        let error = http.get("missing").unwrap_err();
        assert_eq!(
            error.message,
            "Campaign host returned HTTP 404. Rerun after checking permissions and pins."
        );

        let limited: Arc<CampaignTransport> =
            Arc::new(|_, _| Ok(response(429, "{}").header("retry-after", "5")));
        let http = CampaignHttp::new(
            "https://api.example.test/",
            Vec::new(),
            HostHttpOptions {
                request: Some(limited),
                wait: Some(Arc::new(|_| {})),
                now: Some(Arc::new(|| 0.0)),
            },
        )
        .unwrap();
        let error = http.get("r").unwrap_err();
        assert_eq!(
            error.message,
            "Campaign host rate limit reached. Retry later."
        );
    }

    #[test]
    fn request_maps_transport_failures_to_reconcile_message() {
        let transport: Arc<CampaignTransport> = Arc::new(|_, _| Err("offline".into()));
        let http = CampaignHttp::new(
            "https://api.example.test/",
            Vec::new(),
            HostHttpOptions {
                request: Some(transport),
                ..Default::default()
            },
        )
        .unwrap();
        let error = http.get("user").unwrap_err();
        assert_eq!(
            error.message,
            "Campaign host could not be reached. Rerun to reconcile recorded work."
        );
    }
}

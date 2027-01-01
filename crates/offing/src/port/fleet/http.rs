//! Port of `src/fleet/http.ts`.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::port::fleet::archive::DOWNLOAD_LIMIT_MESSAGE;
use crate::port::fleet::host::FleetHostError;
use crate::port::required::{CoreResult, JsError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redirect {
    Error,
    Manual,
}

#[derive(Clone, Debug, Default)]
pub struct HttpResponse {
    pub status: u16,
    headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
}

impl HttpResponse {
    pub fn new(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .push((name.to_ascii_lowercase(), value.to_owned()));
        self
    }

    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn get_header(&self, name: &str) -> Option<&str> {
        let lower = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(key, _)| *key == lower)
            .map(|(_, value)| value.as_str())
    }

    pub fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn text(&self) -> String {
        self.body
            .as_ref()
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
            .unwrap_or_default()
    }
}

pub type Transport =
    dyn Fn(&str, &[(String, String)], Redirect) -> Result<HttpResponse, String> + Send + Sync;
pub type WaitFn = dyn Fn(f64) + Send + Sync;
pub type NowFn = dyn Fn() -> f64 + Send + Sync;

fn system_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as f64)
        .unwrap_or(0.0)
}

fn parse_date(value: &str) -> Option<f64> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(value) {
        return Some(parsed.with_timezone(&Utc).timestamp_millis() as f64);
    }
    if let Ok(parsed) = DateTime::parse_from_rfc2822(value) {
        return Some(parsed.with_timezone(&Utc).timestamp_millis() as f64);
    }
    None
}

fn parse_number(value: &str) -> f64 {
    let trimmed = crate::port::required::js_trim(value);
    if trimmed.is_empty() {
        return 0.0;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

fn rate_limit_delay(response: &HttpResponse, now: f64) -> Option<f64> {
    if response.status != 403 && response.status != 429 {
        return None;
    }
    if let Some(retry) = response.get_header("retry-after") {
        let seconds = parse_number(retry);
        let duration = if seconds.is_finite() {
            seconds * 1000.0
        } else {
            parse_date(retry).map(|date| date - now).unwrap_or(f64::NAN)
        };
        if duration.is_finite() {
            return Some(duration.max(0.0));
        }
    }
    if response.get_header("x-ratelimit-remaining") == Some("0")
        && let Some(reset) = response.get_header("x-ratelimit-reset")
    {
        let reset = parse_number(reset);
        if reset.is_finite() {
            return Some((reset * 1000.0 - now).max(0.0));
        }
    }
    if response.status == 429 {
        return Some(1000.0);
    }
    None
}

/// ```typescript
/// fleetRateLimitDelay(response: Response, now = Date.now()): number | undefined
/// ```
pub fn fleet_rate_limit_delay(response: &HttpResponse, now: Option<f64>) -> Option<f64> {
    rate_limit_delay(response, now.unwrap_or_else(system_now))
}

pub struct FleetClient {
    headers: Vec<(String, String)>,
    denied: String,
    transport: Arc<Transport>,
    wait: Arc<WaitFn>,
    now: Arc<NowFn>,
    blocked_until: Mutex<f64>,
}

impl FleetClient {
    pub fn new(
        headers: Vec<(String, String)>,
        denied: impl Into<String>,
        transport: Arc<Transport>,
        wait: Arc<WaitFn>,
    ) -> Self {
        Self::with_clock(headers, denied, transport, wait, Arc::new(system_now))
    }

    pub fn with_clock(
        headers: Vec<(String, String)>,
        denied: impl Into<String>,
        transport: Arc<Transport>,
        wait: Arc<WaitFn>,
        now: Arc<NowFn>,
    ) -> Self {
        Self {
            headers,
            denied: denied.into(),
            transport,
            wait,
            now,
            blocked_until: Mutex::new(0.0),
        }
    }

    pub fn request(&self, url: &str, redirect: Redirect) -> Result<HttpResponse, FleetHostError> {
        let mut attempt = 0;
        loop {
            let remaining = *self.blocked_until.lock().unwrap() - (self.now)();
            if remaining > 0.0 {
                (self.wait)(remaining);
            }
            let response = (self.transport)(url, &self.headers, redirect).map_err(|error| {
                if error == DOWNLOAD_LIMIT_MESSAGE {
                    FleetHostError::new(error)
                } else {
                    FleetHostError::new("Could not contact the fleet host.")
                }
            })?;
            if redirect == Redirect::Error && matches!(response.status, 301 | 302 | 303 | 307 | 308)
            {
                return Err(FleetHostError::new("Could not contact the fleet host."));
            }
            if response.is_ok() || (redirect == Redirect::Manual && response.status == 302) {
                return Ok(response);
            }
            let delay = rate_limit_delay(&response, (self.now)());
            if let Some(delay) = delay {
                if delay > 120_000.0 || attempt >= 3 {
                    return Err(FleetHostError::new(
                        "Fleet host rate limit reached. Retry later.",
                    ));
                }
                let blocked = (self.now)() + delay.max(100.0);
                let mut guard = self.blocked_until.lock().unwrap();
                if blocked > *guard {
                    *guard = blocked;
                }
                attempt += 1;
                continue;
            }
            if matches!(response.status, 401 | 403 | 404) {
                return Err(FleetHostError::new(self.denied.clone()));
            }
            return Err(FleetHostError::new(format!(
                "Fleet host returned HTTP {}.",
                response.status
            )));
        }
    }

    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }
}

/// JSON body parsing with the baseline's privacy-preserving error.
pub fn fleet_json(response: &HttpResponse) -> CoreResult<Value> {
    let body = response.body.as_deref().unwrap_or(&[]);
    serde_json::from_slice(body)
        .map_err(|_| JsError::new("FleetHostError", "Fleet host returned invalid JSON."))
}

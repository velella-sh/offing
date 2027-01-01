//! Port of `src/fleet-policy/remote.ts`.

use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use crate::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use crate::port::fleet::http::{FleetClient, HttpResponse, NowFn, Redirect, Transport, WaitFn};
use crate::port::fleet::remote::{
    RemoteOptions, github_fleet_host, gitlab_fleet_host, network_transport,
};
use crate::port::fleet_policy::reference::{PolicyReference, is_policy_commit};
use crate::port::package_files::read_bounded_file;
use crate::port::required::{CoreResult, JsError};

const MAX_POLICY_BYTES: usize = 262_144;

fn config_error(message: impl Into<String>) -> JsError {
    JsError::new("ConfigError", message).with_code("invalid-config")
}

fn encode_component(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// ```typescript
/// hostToken(provider: PolicyReference["provider"], env: NodeJS.ProcessEnv): string | undefined
/// ```
pub fn host_token(provider: &str, env: &Value) -> Option<String> {
    let value = |key: &str| {
        env.get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    if provider == "github" {
        value("GITHUB_TOKEN").or_else(|| value("GH_TOKEN"))
    } else {
        value("GITLAB_TOKEN")
    }
}

/// ```typescript
/// responseText(response: Response): Promise<string>
/// ```
pub fn response_text(response: &HttpResponse) -> CoreResult<String> {
    let Some(body) = response.body.as_ref() else {
        return Err(config_error("Remote policy response was empty."));
    };
    if body.len() > MAX_POLICY_BYTES {
        return Err(config_error(
            "Remote policy response exceeds the size limit.",
        ));
    }
    String::from_utf8(body.clone()).map_err(|_| {
        JsError::new(
            "TypeError",
            "The encoded data was not valid for encoding utf-8",
        )
    })
}

/// ```typescript
/// commitFromResponse(text: string, provider: PolicyReference["provider"]): string
/// ```
pub fn commit_from_response(text: &str, provider: &str) -> CoreResult<String> {
    let parsed: Value = serde_json::from_str(text)
        .map_err(|error| JsError::new("SyntaxError", error.to_string()))?;
    if let Some(object) = parsed.as_object() {
        let commit = match provider {
            "github" if object.contains_key("sha") => object.get("sha"),
            "gitlab" if object.contains_key("id") => object.get("id"),
            _ => None,
        };
        if let Some(commit) = commit.and_then(Value::as_str)
            && is_policy_commit(commit)
        {
            return Ok(commit.to_owned());
        }
    }
    Err(config_error("Policy host did not return a valid commit."))
}

/// ```typescript
/// commitEndpoint(reference: PolicyReference): string
/// ```
pub fn commit_endpoint(reference: &PolicyReference) -> String {
    let reference_name = encode_component(&reference.ref_name);
    if reference.provider == "github" {
        format!(
            "https://api.github.com/repos/{}/commits/{reference_name}",
            reference.repository
        )
    } else {
        format!(
            "https://gitlab.com/api/v4/projects/{}/repository/commits/{reference_name}",
            encode_component(&reference.repository)
        )
    }
}

/// ```typescript
/// resolveCommit(reference: PolicyReference, request: typeof fetch | undefined, token?: string): Promise<string>
/// ```
pub fn resolve_commit(
    reference: &PolicyReference,
    request: Option<Arc<Transport>>,
    wait: Option<Arc<WaitFn>>,
    now: Option<Arc<NowFn>>,
    token: Option<&str>,
) -> CoreResult<String> {
    if is_policy_commit(&reference.ref_name) {
        return Ok(reference.ref_name.clone());
    }
    let mut headers = vec![("accept".to_owned(), "application/json".to_owned())];
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        if reference.provider == "github" {
            headers.push(("Authorization".into(), format!("Bearer {token}")));
        } else {
            headers.push(("PRIVATE-TOKEN".into(), token.to_owned()));
        }
    }
    let transport = request.unwrap_or_else(network_transport);
    let wait = wait.unwrap_or_else(|| Arc::new(|_| {}));
    let client = match now {
        Some(now) => FleetClient::with_clock(
            headers,
            "Policy host denied read access.",
            transport,
            wait,
            now,
        ),
        None => FleetClient::new(headers, "Policy host denied read access.", transport, wait),
    };
    let response = client
        .request(&commit_endpoint(reference), Redirect::Error)
        .map_err(|error| JsError::new("FleetHostError", error.message))?;
    let text = response_text(&response)?;
    commit_from_response(&text, &reference.provider)
}

/// ```typescript
/// policyHost(reference: PolicyReference, token?: string): FleetHost
/// ```
pub fn policy_host(
    reference: &PolicyReference,
    token: Option<&str>,
) -> Result<Box<dyn FleetHost>, FleetHostError> {
    if reference.provider == "github" {
        let host = github_fleet_host(token, RemoteOptions::default())?;
        Ok(Box::new(host))
    } else {
        let host = gitlab_fleet_host("https://gitlab.com", token, RemoteOptions::default())?;
        Ok(Box::new(host))
    }
}

fn temporary_directory() -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "offing-fleet-policy-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).map_err(|error| JsError::error(error.to_string()))?;
    Ok(path.to_string_lossy().into_owned())
}

/// ```typescript
/// readAtCommit(host: Pick<FleetHost, "fetchFilesAtCommit">, reference: PolicyReference, commit: string)
/// ```
pub fn read_at_commit(
    host: &dyn FleetHost,
    reference: &PolicyReference,
    commit: &str,
) -> CoreResult<String> {
    let directory = temporary_directory()?;
    let result = (|| -> CoreResult<String> {
        let repository = FleetRepository {
            name: reference.repository.clone(),
            default_branch: None,
            archived: false,
            fork: false,
            disabled: false,
            topics: Vec::new(),
        };
        let path = reference.path.clone();
        let selection =
            FleetSelection::new(vec![format!("/{path}")], move |candidate| candidate == path);
        host.fetch_files_at_commit(&repository, commit, &directory, &selection)
            .map_err(|error| JsError::new("FleetHostError", error.message))?;
        let joined = reference
            .path
            .split('/')
            .fold(Path::new(&directory).to_path_buf(), |path, part| {
                path.join(part)
            });
        let found = read_bounded_file(&joined.to_string_lossy())?;
        let contents = found
            .as_ref()
            .and_then(|value| value.get("contents"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        match contents {
            Some(contents) if contents.len() <= MAX_POLICY_BYTES => Ok(contents),
            _ => Err(config_error(format!(
                "Policy file {} is missing or exceeds the size limit.",
                reference.path
            ))),
        }
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

/// ```typescript
/// fetchRemotePolicy(reference: PolicyReference, request?: typeof fetch, env: NodeJS.ProcessEnv = process.env, host?: Pick<FleetHost, "fetchFilesAtCommit">): Promise<RemotePolicySnapshot>
/// ```
pub fn fetch_remote_policy(
    reference: &PolicyReference,
    request: Option<Arc<Transport>>,
    env: &Value,
    host: Option<&dyn FleetHost>,
) -> CoreResult<Value> {
    let token = host_token(&reference.provider, env);
    let inner = (|| -> CoreResult<Value> {
        let commit = resolve_commit(reference, request, None, None, token.as_deref())?;
        let text = match host {
            Some(host) => read_at_commit(host, reference, &commit)?,
            None => {
                let owned = policy_host(reference, token.as_deref())
                    .map_err(|error| JsError::new("FleetHostError", error.message))?;
                read_at_commit(owned.as_ref(), reference, &commit)?
            }
        };
        Ok(serde_json::json!({ "commit": commit, "text": text }))
    })();
    match inner {
        Ok(value) => Ok(value),
        Err(error) if error.name == "ConfigError" => Err(error),
        Err(error) if error.name == "FleetHostError" => Err(config_error(format!(
            "Remote policy {}: {}",
            reference.source, error.message
        ))),
        Err(_) => Err(config_error(format!(
            "Cannot fetch policy {}; check the provider, reference, and read access.",
            reference.source
        ))),
    }
}

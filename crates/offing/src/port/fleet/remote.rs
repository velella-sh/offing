//! Port of `src/fleet/remote.ts`.

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::Value;

use crate::port::fleet::archive::fetch_archive_tree;
#[cfg(feature = "network")]
use crate::port::fleet::archive::{DOWNLOAD_LIMIT_MESSAGE, MAX_COMPRESSED_BYTES};
use crate::port::fleet::git::{fetch_sparse_tree, is_missing_git};
use crate::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use crate::port::fleet::http::{
    FleetClient, HttpResponse, NowFn, Redirect, Transport, WaitFn, fleet_json,
};
use crate::port::required::{CoreResult, js_trim};

pub const GITHUB_API: &str = "https://api.github.com/";
pub const GITHUB_ORIGIN: &str = "https://github.com/";

const SIMPLE_SEGMENT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-";

/// ```typescript
/// validRepositoryPath(path: string): boolean
/// ```
pub fn valid_repository_path(path: &str) -> bool {
    path.split('/').all(|segment| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|character| SIMPLE_SEGMENT.contains(character))
            && !segment.ends_with('.')
    })
}

/// ```typescript
/// validCommit(commit: string): boolean
/// ```
pub fn valid_commit(commit: &str) -> bool {
    let bytes = commit.as_bytes();
    (bytes.len() == 40 || bytes.len() == 64)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

fn command_stdout_with_timeout(mut command: Command, timeout: Duration) -> Option<String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let output = child.wait_with_output().ok()?;
                return Some(String::from_utf8_lossy(&output.stdout).into_owned());
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => return None,
        }
    }
}

/// ```typescript
/// githubFleetToken(env: NodeJS.ProcessEnv = process.env): Promise<string | undefined>
/// ```
pub fn github_fleet_token(env: &Value) -> CoreResult<Option<String>> {
    let read = |key: &str| {
        env.get(key)
            .and_then(Value::as_str)
            .map(|value| js_trim(value).to_owned())
            .filter(|value| !value.is_empty())
    };
    if let Some(token) = read("GITHUB_TOKEN").or_else(|| read("GH_TOKEN")) {
        return Ok(Some(token));
    }
    let mut command = Command::new("gh");
    command.args(["auth", "token", "--hostname", "github.com"]);
    if cfg!(windows) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
    }
    let result = command_stdout_with_timeout(command, Duration::from_secs(5));
    Ok(result
        .map(|stdout| js_trim(&stdout).to_owned())
        .filter(|value| !value.is_empty()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Url {
    pub scheme: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub port: Option<u16>,
    pub pathname: String,
    pub search: Option<String>,
    pub hash: Option<String>,
}

impl Url {
    pub fn hostname(&self) -> &str {
        &self.host
    }

    pub fn origin(&self) -> String {
        let mut value = format!("{}://{}", self.scheme, self.host);
        if let Some(port) = self.port
            && !((self.scheme == "https" && port == 443) || (self.scheme == "http" && port == 80))
        {
            value.push_str(&format!(":{port}"));
        }
        value
    }

    pub fn href(&self) -> String {
        let mut value = String::new();
        value.push_str(&self.scheme);
        value.push_str("://");
        if !self.username.is_empty() || !self.password.is_empty() {
            value.push_str(&self.username);
            if !self.password.is_empty() {
                value.push(':');
                value.push_str(&self.password);
            }
            value.push('@');
        }
        value.push_str(&self.host);
        if let Some(port) = self.port
            && !((self.scheme == "https" && port == 443) || (self.scheme == "http" && port == 80))
        {
            value.push_str(&format!(":{port}"));
        }
        value.push_str(&self.pathname);
        if let Some(search) = &self.search {
            value.push('?');
            value.push_str(search);
        }
        if let Some(hash) = &self.hash {
            value.push('#');
            value.push_str(hash);
        }
        value
    }
}

/// ```typescript
/// parseUrl(text: string): URL | null
/// ```
pub fn parse_url(text: &str) -> Option<Url> {
    let text = text.trim_matches(|character: char| character <= ' ');
    let (scheme, rest) = text.split_once("://")?;
    if scheme.is_empty() {
        return None;
    }
    let scheme = scheme.to_ascii_lowercase();
    let slash = rest.find('/');
    let (authority, tail) = match slash {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    let (without_hash, hash) = match tail.split_once('#') {
        Some((before, after)) => (before, Some(after.to_owned())),
        None => (tail, None),
    };
    let (path, search) = match without_hash.split_once('?') {
        Some((before, after)) => (before, Some(after.to_owned())),
        None => (without_hash, None),
    };
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((userinfo, hostport)) => (Some(userinfo), hostport),
        None => (None, authority),
    };
    let (username, password) = match userinfo {
        Some(value) => match value.split_once(':') {
            Some((username, password)) => (username.to_owned(), password.to_owned()),
            None => (value.to_owned(), String::new()),
        },
        None => (String::new(), String::new()),
    };
    let (host, port) = if hostport.starts_with('[') {
        let end = hostport.find(']')?;
        let host = hostport[..=end].to_ascii_lowercase();
        let remainder = &hostport[end + 1..];
        if let Some(port_text) = remainder.strip_prefix(':') {
            let port = port_text.parse::<u16>().ok()?;
            (host, Some(port))
        } else if remainder.is_empty() {
            (host, None)
        } else {
            return None;
        }
    } else {
        match hostport.rsplit_once(':') {
            Some((host, port_text)) if !port_text.is_empty() => {
                let port = port_text.parse::<u16>().ok()?;
                (host.to_ascii_lowercase(), Some(port))
            }
            Some((host, _)) => (host.to_ascii_lowercase(), None),
            None => (hostport.to_ascii_lowercase(), None),
        }
    };
    if host.is_empty() {
        return None;
    }
    let pathname = if path.is_empty() {
        "/".to_owned()
    } else if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    Some(Url {
        scheme,
        username,
        password,
        host,
        port,
        pathname,
        search,
        hash,
    })
}

fn resolve_url(base: &str, relative: &str) -> String {
    if relative.contains("://") {
        return relative.to_owned();
    }
    let (relative, hash) = match relative.split_once('#') {
        Some((before, after)) => (before, Some(after.to_owned())),
        None => (relative, None),
    };
    let (relative_path, search) = match relative.split_once('?') {
        Some((before, after)) => (before, Some(after.to_owned())),
        None => (relative, None),
    };
    if let Some(mut url) = parse_url(base) {
        if relative_path.starts_with('/') {
            url.pathname = relative_path.to_owned();
        } else {
            let directory = match url.pathname.rfind('/') {
                Some(index) => &url.pathname[..=index],
                None => "/",
            };
            url.pathname = format!("{directory}{relative_path}");
        }
        url.search = search;
        url.hash = hash;
        return url.href();
    }
    if base.ends_with('/') {
        format!("{base}{relative}")
    } else {
        format!("{base}/{relative}")
    }
}

/// ```typescript
/// gitlabBase(value: string): URL
/// ```
pub fn gitlab_base(value: &str) -> Result<Url, FleetHostError> {
    let Some(mut url) = parse_url(value) else {
        return Err(FleetHostError::new(
            "GitLab needs an HTTPS origin (HTTP is supported for loopback fixtures).",
        ));
    };
    let loopback = ["127.0.0.1", "localhost", "[::1]"]
        .iter()
        .any(|host| *host == url.hostname());
    if !(url.scheme == "https" || (url.scheme == "http" && loopback)) {
        return Err(FleetHostError::new(
            "GitLab needs an HTTPS origin (HTTP is supported for loopback fixtures).",
        ));
    }
    if !url.username.is_empty()
        || !url.password.is_empty()
        || url.search.as_deref().is_some_and(|value| !value.is_empty())
        || url.hash.as_deref().is_some_and(|value| !value.is_empty())
    {
        return Err(FleetHostError::new(
            "GitLab URL must not contain credentials, query parameters or a fragment.",
        ));
    }
    if !url.pathname.ends_with('/') {
        url.pathname.push('/');
    }
    Ok(url)
}

fn encode_component(text: &str) -> String {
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

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let a = u32::from(chunk[0]);
        let b = u32::from(*chunk.get(1).unwrap_or(&0));
        let c = u32::from(*chunk.get(2).unwrap_or(&0));
        let value = (a << 16) | (b << 8) | c;
        out.push(TABLE[((value >> 18) & 63) as usize] as char);
        out.push(TABLE[((value >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((value >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(value & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn credentials(token: Option<&str>, gitlab: bool) -> Option<String> {
    let token = token?;
    let username = if gitlab { "oauth2" } else { "x-access-token" };
    Some(base64_encode(format!("{username}:{token}").as_bytes()))
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|entry| entry.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn repository_from_json(value: &Value, gitlab: bool) -> Result<FleetRepository, FleetHostError> {
    let Some(row) = value.as_object() else {
        return Err(FleetHostError::new(
            "Fleet host returned an invalid record.",
        ));
    };
    let name = if gitlab {
        row.get("path_with_namespace")
    } else {
        row.get("full_name")
    };
    let Some(name) = name.and_then(Value::as_str) else {
        return Err(FleetHostError::new(
            "Fleet host returned an invalid repository name.",
        ));
    };
    if !valid_repository_path(name) {
        return Err(FleetHostError::new(
            "Fleet host returned an invalid repository name.",
        ));
    }
    let default_branch = row
        .get("default_branch")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let fork = if gitlab {
        row.get("forked_from_project")
            .is_some_and(|value| !value.is_null())
    } else {
        row.get("fork").and_then(Value::as_bool) == Some(true)
    };
    Ok(FleetRepository {
        name: name.to_owned(),
        default_branch,
        archived: row.get("archived").and_then(Value::as_bool) == Some(true),
        disabled: row.get("disabled").and_then(Value::as_bool) == Some(true)
            || row.get("pending_delete").and_then(Value::as_bool) == Some(true),
        fork,
        topics: strings(
            row.get("topics")
                .filter(|value| !value.is_null())
                .or_else(|| row.get("tag_list")),
        ),
    })
}

fn object_value(value: &Value) -> Result<&serde_json::Map<String, Value>, FleetHostError> {
    value
        .as_object()
        .ok_or_else(|| FleetHostError::new("Fleet host returned an invalid record."))
}

fn batch_path(namespace: &str, page: u32, gitlab: bool) -> String {
    let encoded = encode_component(namespace);
    if gitlab {
        format!(
            "groups/{encoded}/projects?include_subgroups=true&with_shared=false&per_page=100&page={page}"
        )
    } else {
        format!("orgs/{encoded}/repos?type=all&per_page=100&page={page}")
    }
}

fn has_next(response: &HttpResponse, page: u32) -> bool {
    if response.get_header("x-next-page") == Some((page + 1).to_string().as_str()) {
        return true;
    }
    let link = response.get_header("link").unwrap_or("");
    Regex::new(r#"\brel="?next"?\b"#)
        .map(|pattern| pattern.is_match(link))
        .unwrap_or(false)
}

fn branch_path(repo: &FleetRepository, gitlab: bool) -> String {
    let branch = encode_component(repo.default_branch.as_deref().unwrap_or("HEAD"));
    if gitlab {
        format!(
            "projects/{}/repository/branches/{branch}",
            encode_component(&repo.name)
        )
    } else {
        format!("repos/{}/branches/{branch}", repo.name)
    }
}

fn archive_path(repo: &FleetRepository, commit: &str, gitlab: bool) -> String {
    if gitlab {
        format!(
            "projects/{}/repository/archive.tar.gz?sha={commit}",
            encode_component(&repo.name)
        )
    } else {
        format!("repos/{}/tarball/{commit}", repo.name)
    }
}

struct TransportState {
    api: String,
    base: String,
    gitlab: bool,
    request: FleetClient,
    archive_request: FleetClient,
    credential: Option<String>,
}

impl TransportState {
    fn list_repositories(&self, namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        if !valid_repository_path(namespace) || (!self.gitlab && namespace.contains('/')) {
            return Err(FleetHostError::new(
                "Provide a GitHub organization or a GitLab group path.",
            ));
        }
        let mut selected: Vec<FleetRepository> = Vec::new();
        for page in 1..=1000u32 {
            let url = resolve_url(&self.api, &batch_path(namespace, page, self.gitlab));
            let response = self.request.request(&url, Redirect::Error)?;
            let body = fleet_json(&response).map_err(|error| FleetHostError::new(error.message))?;
            let Some(items) = body.as_array() else {
                return Err(FleetHostError::new(
                    "Fleet host did not return an array of repositories.",
                ));
            };
            for entry in items {
                let repo = repository_from_json(entry, self.gitlab)?;
                let prefix = format!("{}/", namespace.to_lowercase());
                if repo.name.to_lowercase().starts_with(&prefix) {
                    if let Some(existing) = selected.iter_mut().find(|item| item.name == repo.name)
                    {
                        *existing = repo;
                    } else {
                        selected.push(repo);
                    }
                }
            }
            if !has_next(&response, page) {
                return Ok(selected);
            }
        }
        Err(FleetHostError::new(
            "Fleet repository listing exceeded the pagination limit.",
        ))
    }

    fn branch_head(&self, repo: &FleetRepository) -> Result<String, FleetHostError> {
        let url = resolve_url(&self.api, &branch_path(repo, self.gitlab));
        let response = self.request.request(&url, Redirect::Error)?;
        let body = fleet_json(&response).map_err(|error| FleetHostError::new(error.message))?;
        let branch = object_value(&body)?;
        let commit = object_value(
            branch
                .get("commit")
                .ok_or_else(|| FleetHostError::new("Fleet host returned an invalid record."))?,
        )?;
        let value = if self.gitlab {
            commit.get("id")
        } else {
            commit.get("sha")
        };
        match value.and_then(Value::as_str) {
            Some(commit) if valid_commit(commit) => Ok(commit.to_owned()),
            _ => Err(FleetHostError::new("Invalid fleet commit SHA.")),
        }
    }

    fn workflow_commit(&self, repository: &str, reference: &str) -> Result<String, FleetHostError> {
        if !valid_repository_path(repository) || !valid_repository_path(reference) {
            return Err(FleetHostError::new("Invalid reusable workflow reference."));
        }
        let path = format!("repos/{repository}/commits/{}", encode_component(reference));
        let url = resolve_url(&self.api, &path);
        let response = self.request.request(&url, Redirect::Error)?;
        let body = fleet_json(&response).map_err(|error| FleetHostError::new(error.message))?;
        let value = object_value(&body)?.get("sha");
        match value.and_then(Value::as_str) {
            Some(commit) if valid_commit(commit) => Ok(commit.to_owned()),
            _ => Err(FleetHostError::new("Invalid fleet commit SHA.")),
        }
    }

    fn fetch_pinned(
        &self,
        repo: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        if !valid_repository_path(&repo.name) || !valid_commit(commit) {
            return Err(FleetHostError::new(
                "Invalid fleet repository or commit SHA.",
            ));
        }
        let clone = resolve_url(&self.base, &format!("{}.git", repo.name));
        match fetch_sparse_tree(
            &clone,
            commit,
            directory,
            selection,
            self.credential.as_deref(),
        ) {
            Ok(bytes) => return Ok(bytes),
            Err(error) if is_missing_git(&error) => {}
            Err(error) => return Err(FleetHostError::new(error.message)),
        }
        let path = archive_path(repo, commit, self.gitlab);
        let url = resolve_url(&self.api, &path);
        let response = self.request.request(&url, Redirect::Manual)?;
        if response.is_ok() {
            return fetch_archive_tree(response.body.as_deref(), directory, selection)
                .map_err(|error| FleetHostError::new(error.message));
        }
        let destination = parse_url(response.get_header("location").unwrap_or(""));
        if self.gitlab
            || destination.as_ref().is_none_or(|url| {
                url.origin() != "https://codeload.github.com"
                    || !url.username.is_empty()
                    || !url.password.is_empty()
            })
        {
            return Err(FleetHostError::new(
                "Fleet archive redirect left the allowed download origin.",
            ));
        }
        let destination = destination.unwrap();
        let redirect_response = self
            .archive_request
            .request(&destination.href(), Redirect::Error)?;
        fetch_archive_tree(redirect_response.body.as_deref(), directory, selection)
            .map_err(|error| FleetHostError::new(error.message))
    }
}

/// Options for the recorded/injected remote Fleet transport.
#[derive(Clone, Default)]
pub struct RemoteOptions {
    pub api: Option<String>,
    pub origin: Option<String>,
    pub transport: Option<Arc<Transport>>,
    pub wait: Option<Arc<WaitFn>>,
    pub now: Option<Arc<NowFn>>,
}

pub fn network_transport() -> Arc<Transport> {
    default_transport()
}

fn default_transport() -> Arc<Transport> {
    #[cfg(feature = "network")]
    {
        Arc::new(|url, headers, redirect| {
            let config = ureq::config::Config::builder()
                .http_status_as_error(false)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(120)))
                .build();
            let agent: ureq::Agent = config.into();
            let mut request = agent.get(url);
            for (name, value) in headers {
                request = request.header(name.as_str(), value.as_str());
            }
            let _ = redirect;
            match request.call() {
                Ok(mut response) => {
                    let status = response.status().as_u16();
                    let mut output = HttpResponse::new(status);
                    for (name, value) in response.headers() {
                        if let Ok(text) = value.to_str() {
                            output = output.header(name.as_str(), text);
                        }
                    }
                    match response
                        .body_mut()
                        .with_config()
                        .limit(MAX_COMPRESSED_BYTES as u64)
                        .read_to_vec()
                    {
                        Ok(bytes) => Ok(output.body(bytes)),
                        Err(ureq::Error::BodyExceedsLimit(_)) => {
                            Err(DOWNLOAD_LIMIT_MESSAGE.to_owned())
                        }
                        Err(error) => Err(error.to_string()),
                    }
                }
                Err(error) => Err(error.to_string()),
            }
        })
    }
    #[cfg(not(feature = "network"))]
    {
        Arc::new(|_url, _headers, _redirect| Err("network feature is disabled".into()))
    }
}

pub struct RemoteFleetHost {
    origin: String,
    gitlab: bool,
    state: TransportState,
}

fn remote_fleet_host(
    api: Url,
    base: Url,
    gitlab: bool,
    token: Option<&str>,
    options: RemoteOptions,
) -> Result<RemoteFleetHost, FleetHostError> {
    if let Some(token) = token
        && !token.is_empty()
        && !token
            .chars()
            .all(|character| ('!'..='~').contains(&character))
    {
        return Err(FleetHostError::new(
            "Fleet token must contain visible ASCII characters only.",
        ));
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        if gitlab {
            headers.push(("PRIVATE-TOKEN".into(), token.to_owned()));
        } else {
            headers.push(("Authorization".into(), format!("Bearer {token}")));
        }
    }
    headers.push((
        "accept".into(),
        if gitlab {
            "application/json"
        } else {
            "application/vnd.github+json"
        }
        .into(),
    ));
    let denied = if gitlab {
        "GitLab denied access. Set GITLAB_TOKEN with read_api and read_repository access."
    } else {
        "GitHub denied access. Use GITHUB_TOKEN, GH_TOKEN or gh auth login with repository Metadata and Contents read access."
    };
    let transport = options.transport.unwrap_or_else(default_transport);
    let wait: Arc<WaitFn> = options.wait.unwrap_or_else(|| {
        Arc::new(|millis| std::thread::sleep(Duration::from_secs_f64(millis / 1000.0)))
    });
    let now: Arc<NowFn> = options.now.unwrap_or_else(|| {
        Arc::new(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_millis() as f64)
                .unwrap_or(0.0)
        })
    });
    let request = FleetClient::with_clock(
        headers.clone(),
        denied,
        transport.clone(),
        wait.clone(),
        now.clone(),
    );
    let archive_request = FleetClient::with_clock(Vec::new(), denied, transport, wait, now);
    let api_href = api.href();
    let base_href = base.href();
    let origin = base_href.trim_end_matches('/').to_owned();
    Ok(RemoteFleetHost {
        origin,
        gitlab,
        state: TransportState {
            api: api_href,
            base: base_href,
            gitlab,
            request,
            archive_request,
            credential: credentials(token, gitlab),
        },
    })
}

impl FleetHost for RemoteFleetHost {
    fn origin(&self) -> &str {
        &self.origin
    }

    fn list_repositories(&self, namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        self.state.list_repositories(namespace)
    }

    fn read_repository(&self, name: &str) -> Option<Result<FleetRepository, FleetHostError>> {
        if self.gitlab {
            return None;
        }
        Some((|| {
            if !valid_repository_path(name) || name.split('/').count() != 2 {
                return Err(FleetHostError::new("Invalid GitHub repository name."));
            }
            let url = resolve_url(&self.state.api, &format!("repos/{name}"));
            let response = self.state.request.request(&url, Redirect::Error)?;
            let body = fleet_json(&response).map_err(|error| FleetHostError::new(error.message))?;
            repository_from_json(&body, false)
        })())
    }

    fn read_default_branch_head(
        &self,
        repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        self.state.branch_head(repository)
    }

    fn resolve_workflow_ref(
        &self,
        repository: &str,
        reference: &str,
    ) -> Option<Result<String, FleetHostError>> {
        if self.gitlab {
            return None;
        }
        Some(self.state.workflow_commit(repository, reference))
    }

    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        self.state
            .fetch_pinned(repository, commit, directory, selection)
    }
}

/// ```typescript
/// fetchPublicTree(name: string, directory: string, selection: FleetSelection, origin = GITHUB_ORIGIN): Promise<number>
/// ```
pub fn fetch_public_tree(
    name: &str,
    directory: &str,
    selection: &FleetSelection,
    origin: Option<&str>,
) -> CoreResult<f64> {
    let origin = origin.unwrap_or(GITHUB_ORIGIN);
    let clone = resolve_url(origin, &format!("{name}.git"));
    fetch_sparse_tree(&clone, "HEAD", directory, selection, None)
}

/// ```typescript
/// forgeApi(gitlab: boolean, base: URL): URL
/// ```
pub fn forge_api(gitlab: bool, base: &Url) -> Url {
    if gitlab {
        let href = resolve_url(&base.href(), "api/v4/");
        parse_url(&href).unwrap_or_else(|| base.clone())
    } else {
        parse_url(GITHUB_API).expect("valid GitHub API URL")
    }
}

/// ```typescript
/// githubFleetHost(token?: string, options: RemoteOptions = {}): FleetHost
/// ```
pub fn github_fleet_host(
    token: Option<&str>,
    options: RemoteOptions,
) -> Result<RemoteFleetHost, FleetHostError> {
    let api_text = options.api.clone().unwrap_or_else(|| GITHUB_API.into());
    let origin_text = options
        .origin
        .clone()
        .unwrap_or_else(|| GITHUB_ORIGIN.into());
    let api = parse_url(&api_text).ok_or_else(|| FleetHostError::new("Invalid fleet host URL."))?;
    let base =
        parse_url(&origin_text).ok_or_else(|| FleetHostError::new("Invalid fleet host URL."))?;
    remote_fleet_host(api, base, false, token, options)
}

/// ```typescript
/// gitlabFleetHost(url: string, token?: string, options: RemoteOptions = {}): FleetHost
/// ```
pub fn gitlab_fleet_host(
    url: &str,
    token: Option<&str>,
    options: RemoteOptions,
) -> Result<RemoteFleetHost, FleetHostError> {
    let base = gitlab_base(url)?;
    let api = forge_api(true, &base);
    remote_fleet_host(api, base, true, token, options)
}

/// ```typescript
/// fleetHostFor(gitlab?: boolean, gitlabUrl?: string): Promise<FleetHost>
/// ```
pub fn fleet_host_for(
    gitlab: bool,
    gitlab_url: Option<&str>,
) -> Result<Box<dyn FleetHost>, FleetHostError> {
    if gitlab || gitlab_url.is_some() {
        let token = std::env::var("GITLAB_TOKEN")
            .ok()
            .map(|value| js_trim(&value).to_owned())
            .filter(|value| !value.is_empty());
        let host = gitlab_fleet_host(
            gitlab_url.unwrap_or("https://gitlab.com"),
            token.as_deref(),
            RemoteOptions::default(),
        )?;
        return Ok(Box::new(host));
    }
    let env: Value = serde_json::Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    );
    let token = github_fleet_token(&env).map_err(|error| FleetHostError::new(error.message))?;
    let host = github_fleet_host(token.as_deref(), RemoteOptions::default())?;
    Ok(Box::new(host))
}

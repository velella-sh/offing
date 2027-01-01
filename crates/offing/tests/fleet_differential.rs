use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use offing::differential::{Outcome, replay};
use offing::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use offing::port::fleet::http::{HttpResponse, Redirect, Transport};
use offing::port::fleet::remote::RemoteOptions;
use offing::port::fleet::rollout::topology::{TopologyReader, WorkflowLocation, WorkflowTree};
use offing::port::required::JsError;
use offing::types::{Finding, ScanResult, Severity, SourceLocation};
use serde::Serialize;
use serde_json::{Map, Value, json};

const RECORDING: &str = include_str!("../../../rust/module-cases/fleet.json");

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(float) = number.as_f64()
                && number.is_f64()
                && float.is_finite()
                && float.fract() == 0.0
                && float.abs() <= 9_007_199_254_740_992.0
            {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value_outcome(value: Value) -> Result<Outcome, String> {
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn serialize_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    value_outcome(serde_json::to_value(value).map_err(|error| error.to_string())?)
}

fn error_object(error: &JsError) -> Value {
    let mut object = Map::new();
    let name = if error.name == "FleetHostError" {
        "Error"
    } else {
        error.name.as_str()
    };
    object.insert("name".into(), Value::String(name.to_owned()));
    object.insert("message".into(), Value::String(error.message.clone()));
    if let Some(code) = &error.code {
        object.insert("code".into(), Value::String(code.clone()));
    }
    Value::Object(object)
}

fn error_outcome(error: JsError) -> Result<Outcome, String> {
    Ok(Outcome::Error {
        name: if error.name == "FleetHostError" {
            "Error".into()
        } else {
            error.name
        },
        message: error.message,
        code: error.code,
    })
}

fn result_value(result: offing::port::required::CoreResult<Value>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => error_outcome(error),
    }
}

fn string<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn strings(input: &Value, key: &str) -> Vec<String> {
    input
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn normalize_workflow(workflow: &offing::port::fleet::rollout::topology::Workflow) -> Value {
    let inputs_value = |inputs: &offing::port::fleet::rollout::topology::Inputs| -> Value {
        Value::Object(
            inputs
                .0
                .iter()
                .map(|(key, value)| (key.clone(), Value::String(value.clone())))
                .collect(),
        )
    };
    let uses = |entries: &[offing::port::fleet::rollout::topology::NodeUse]| -> Vec<Value> {
        entries
            .iter()
            .map(|entry| {
                json!({
                    "uses": entry.uses,
                    "inputs": inputs_value(&entry.inputs),
                })
            })
            .collect()
    };
    json!({
        "standalone": workflow.standalone,
        "callable": workflow.callable,
        "defaults": inputs_value(&workflow.defaults),
        "actions": uses(&workflow.actions),
        "calls": uses(&workflow.calls),
    })
}

struct FixtureHost {
    input: Value,
    fetches: Mutex<Vec<Value>>,
}

impl FixtureHost {
    fn new(input: Value) -> Self {
        Self {
            input,
            fetches: Mutex::new(Vec::new()),
        }
    }
}

impl FleetHost for FixtureHost {
    fn origin(&self) -> &str {
        self.input
            .get("origin")
            .and_then(Value::as_str)
            .unwrap_or("https://github.com")
    }

    fn list_repositories(&self, _namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        if let Some(message) = self.input.get("listError").and_then(Value::as_str) {
            return Err(FleetHostError::new(message));
        }
        serde_json::from_value::<Vec<FleetRepository>>(
            self.input
                .get("repositories")
                .cloned()
                .unwrap_or(Value::Array(Vec::new())),
        )
        .map_err(|error| FleetHostError::new(error.to_string()))
    }

    fn read_default_branch_head(
        &self,
        repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        self.input
            .get("heads")
            .and_then(|heads| heads.get(&repository.name))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| FleetHostError::new("missing head"))
    }

    fn resolve_workflow_ref(
        &self,
        repository: &str,
        reference: &str,
    ) -> Option<Result<String, FleetHostError>> {
        if self.input.get("hasResolver").and_then(Value::as_bool) != Some(true) {
            return None;
        }
        let key = format!("{repository}@{reference}");
        let value = self
            .input
            .get("resolver")
            .and_then(|resolver| resolver.get(&key));
        Some(match value {
            Some(Value::String(commit)) => Ok(commit.clone()),
            _ => Err(FleetHostError::new("denied")),
        })
    }

    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        let key = format!("{}@{commit}", repository.name);
        self.fetches.lock().unwrap().push(json!({
            "name": repository.name,
            "commit": commit,
            "patterns": selection.patterns,
            "includesPackage": selection.includes("package.json"),
        }));
        let files = match self.input.get("files").and_then(|files| files.get(&key)) {
            Some(Value::Object(files)) => files.clone(),
            _ => return Err(FleetHostError::new("unavailable")),
        };
        let mut bytes = 0usize;
        for (path, content) in files {
            let Some(content) = content.as_str() else {
                continue;
            };
            let target = std::path::Path::new(directory).join(&path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| FleetHostError::new(error.to_string()))?;
            }
            std::fs::write(&target, content)
                .map_err(|error| FleetHostError::new(error.to_string()))?;
            bytes += content.len();
        }
        Ok(bytes as f64)
    }
}

struct FixtureReader {
    trees: HashMap<String, HashMap<String, Value>>,
    refs: HashMap<String, Value>,
    has_resolver: bool,
    cache: Mutex<HashMap<String, WorkflowTree>>,
}

impl TopologyReader for FixtureReader {
    fn read(
        &self,
        location: &WorkflowLocation,
    ) -> offing::port::required::CoreResult<Option<WorkflowTree>> {
        let key = format!("{}@{}", location.repository, location.commit);
        let Some(sources) = self.trees.get(&key) else {
            return Ok(None);
        };
        if let Some(cached) = self.cache.lock().unwrap().get(&key) {
            return Ok(Some(cached.clone()));
        }
        let mut tree = WorkflowTree::new();
        for (path, source) in sources {
            let workflow = match source {
                Value::String(text) => {
                    offing::port::fleet::rollout::topology::parse_rollout_workflow(text)
                }
                _ => None,
            };
            tree.insert(path.clone(), workflow);
        }
        self.cache.lock().unwrap().insert(key, tree.clone());
        Ok(Some(tree))
    }

    fn resolve_ref(&self, repository: &str, reference: &str) -> Option<Option<String>> {
        if !self.has_resolver {
            return None;
        }
        let key = format!("{repository}@{reference}");
        Some(match self.refs.get(&key) {
            Some(Value::String(commit)) => Some(commit.clone()),
            _ => None,
        })
    }
}

struct PolicyHost {
    files: Map<String, Value>,
    reference_path: String,
    calls: Mutex<Vec<Value>>,
}

impl FleetHost for PolicyHost {
    fn origin(&self) -> &str {
        "https://github.com"
    }
    fn list_repositories(&self, _namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError> {
        Err(FleetHostError::new("unused"))
    }
    fn read_default_branch_head(
        &self,
        _repository: &FleetRepository,
    ) -> Result<String, FleetHostError> {
        Err(FleetHostError::new("unused"))
    }
    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError> {
        self.calls.lock().unwrap().push(json!({
            "name": repository.name,
            "commit": commit,
            "patterns": selection.patterns,
            "includesPath": selection.includes(&self.reference_path),
            "excludesOther": !selection.includes("other.json"),
        }));
        let mut bytes = 0usize;
        for (path, content) in &self.files {
            let Some(content) = content.as_str() else {
                continue;
            };
            let target = std::path::Path::new(directory).join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| FleetHostError::new(error.to_string()))?;
            }
            std::fs::write(&target, content)
                .map_err(|error| FleetHostError::new(error.to_string()))?;
            bytes += content.len();
        }
        Ok(bytes as f64)
    }
}

fn make_transport(routes: &Map<String, Value>, requests: Arc<Mutex<Vec<Value>>>) -> Arc<Transport> {
    let routes = routes.clone();
    Arc::new(
        move |url: &str, headers: &[(String, String)], redirect: Redirect| {
            let header = |name: &str| -> Option<String> {
                headers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value.clone())
            };
            requests.lock().unwrap().push(json!({
                "url": url,
                "authorization": header("authorization"),
                "privateToken": header("private-token"),
                "accept": header("accept"),
                "redirect": match redirect {
                    Redirect::Error => "error",
                    Redirect::Manual => "manual",
                },
            }));
            let Some(route) = routes.get(url) else {
                return Ok(HttpResponse::new(404).body("not routed".as_bytes().to_vec()));
            };
            let status = route.get("status").and_then(Value::as_u64).unwrap_or(200) as u16;
            let mut response = HttpResponse::new(status);
            if let Some(headers) = route.get("headers").and_then(Value::as_object) {
                for (key, value) in headers {
                    if let Some(text) = value.as_str() {
                        response = response.header(key, text);
                    }
                }
            }
            let body = route.get("body");
            match body {
                None | Some(Value::Null) => Ok(response),
                Some(Value::String(text)) => Ok(response.body(text.as_bytes().to_vec())),
                Some(value) => Ok(
                    response.body(serde_json::to_vec(value).map_err(|error| error.to_string())?)
                ),
            }
        },
    )
}

fn temporary_directory(prefix: &str) -> Result<String, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "offing-fleet-diff-{prefix}-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn run(input: &Value) -> Result<Outcome, String> {
    let op = string(input, "op")?;
    match op {
        "codeowners" => {
            let rules = offing::port::codeowners::parse_codeowners(
                string(input, "text")?,
                input.get("host").and_then(Value::as_str),
            )
            .map_err(|error| error.message)?;
            let mut owners: Vec<Value> = Vec::new();
            for path in strings(input, "paths") {
                owners.push(json!(
                    offing::port::codeowners::owners_of(&rules, &path)
                        .map_err(|error| error.message)?
                ));
            }
            let groups = offing::port::codeowners::group_by_owner(
                &json!({
                    "root": "/repo",
                    "findings": input.get("findings").cloned().unwrap_or(Value::Array(Vec::new())),
                }),
                &rules,
                input.get("codeowners").and_then(Value::as_str),
            )
            .map_err(|error| error.message)?;
            let text = offing::port::codeowners::render_owner_groups_text(&groups)
                .map_err(|error| error.message)?;
            serialize_outcome(json!({"owners": owners, "groups": groups, "text": text}))
        }
        "forecastBuild" => {
            let repositories = input
                .get("repositories")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            result_value(offing::port::fleet_forecast::model::build_fleet_forecast(
                &repositories,
                string(input, "today")?,
            ))
        }
        "forecastCompare" => {
            serialize_outcome(offing::port::fleet_forecast::model::compare_fleet_forecast(
                input.get("previous").unwrap_or(&Value::Null),
                input.get("current").unwrap_or(&Value::Null),
                input
                    .get("observations")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            ))
        }
        "forecastText" => serialize_outcome(
            offing::port::fleet_forecast::render::render_fleet_forecast_text(
                input.get("forecast").unwrap_or(&Value::Null),
                string(input, "by")?,
            )
            .map_err(|error| error.message)?,
        ),
        "forecastCard" => serialize_outcome(
            offing::port::fleet_forecast::render::render_fleet_forecast_card(
                input.get("forecast").unwrap_or(&Value::Null),
                string(input, "theme")?,
            )
            .map_err(|error| error.message)?,
        ),
        "forecastCalendars" => serialize_outcome(
            offing::port::fleet_forecast::render::render_fleet_calendars(
                input.get("forecast").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?,
        ),
        "forecastDigests" => serialize_outcome(
            offing::port::fleet_forecast::render::render_fleet_digests(
                input.get("forecast").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?,
        ),
        "fallback" => serialize_outcome(
            offing::port::fleet_forecast::capture::apply_fallback_owners(
                input
                    .get("repositories")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                input.get("owners").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?,
        ),
        "forecastRecording" => {
            let source = input.get("source").unwrap_or(&Value::Null);
            match offing::port::fleet_forecast::input::parse_forecast_recording(source) {
                Ok(value) => value_outcome(json!({"ok": true, "value": value})),
                Err(error) => value_outcome(json!({"ok": false, "error": error_object(&error)})),
            }
        }
        "ics" => {
            if input.get("kind").and_then(Value::as_str) == Some("calendar") {
                serialize_outcome(
                    offing::port::forecast_ics::render_deadline_calendar(
                        string(input, "today")?,
                        input
                            .get("deadlines")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]),
                    )
                    .map_err(|error| error.message)?,
                )
            } else {
                serialize_outcome(
                    offing::port::forecast_ics::render_forecast_ics(
                        input.get("forecast").unwrap_or(&Value::Null),
                        input
                            .get("findings")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice),
                    )
                    .map_err(|error| error.message)?,
                )
            }
        }
        "shared" => match string(input, "fn")? {
            "displayLocation" => {
                let location: SourceLocation =
                    serde_json::from_value(input.get("location").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                serialize_outcome(
                    offing::port::reporters::shared::display_location(&location)
                        .map_err(|error| error.message)?,
                )
            }
            "compare" => serialize_outcome(
                offing::port::reporters::shared::compare(
                    string(input, "left")?,
                    string(input, "right")?,
                )
                .map_err(|error| error.message)?,
            ),
            "findingOrder" => {
                let left: Finding =
                    serde_json::from_value(input.get("left").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                let right: Finding =
                    serde_json::from_value(input.get("right").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                serialize_outcome(
                    offing::port::reporters::shared::finding_order(&left, &right)
                        .map_err(|error| error.message)?,
                )
            }
            "describeData" => {
                let data: offing::types::DataInfo =
                    serde_json::from_value(input.get("data").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                serialize_outcome(
                    offing::port::reporters::shared::describe_data(&data)
                        .map_err(|error| error.message)?,
                )
            }
            "severityRank" => {
                let severity: Severity =
                    serde_json::from_value(input.get("severity").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                serialize_outcome(
                    offing::port::reporters::shared::severity_rank(&severity)
                        .map_err(|error| error.message)?,
                )
            }
            "escapeMarkdown" => serialize_outcome(
                offing::port::reporters::shared::escape_markdown(
                    input.get("value").unwrap_or(&Value::Null),
                )
                .map_err(|error| error.message)?,
            ),
            _ => Err("unknown shared function".into()),
        },
        "fleetMatches" => {
            let patterns = strings(input, "patterns");
            value_outcome(json!(offing::port::fleet::index::matches(
                string(input, "name")?,
                Some(&patterns),
            )))
        }
        "fleetSkip" => {
            let repo: FleetRepository =
                serde_json::from_value(input.get("repo").cloned().unwrap_or(Value::Null))
                    .map_err(|error| error.to_string())?;
            let reason = offing::port::fleet::index::fleet_skip_reason(
                &repo,
                input.get("options").unwrap_or(&Value::Null),
                input.get("pinned").and_then(Value::as_bool) == Some(true),
            );
            value_outcome(json!(reason))
        }
        "fleetInputs" => {
            let host = Arc::new(FixtureHost::new(input.clone()));
            let pins = input.get("pins").and_then(Value::as_array).map(|pins| {
                pins.iter()
                    .map(|pin| {
                        (
                            pin.get("repository")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            pin.get("branch").and_then(Value::as_str).map(str::to_owned),
                            pin.get("commit")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                        )
                    })
                    .collect::<Vec<_>>()
            });
            let inputs = offing::port::fleet::index::fleet_inputs(
                host.as_ref(),
                string(input, "namespace")?,
                pins.as_deref(),
            )
            .map_err(|error| error.message)?;
            let mapped: Vec<Value> = inputs
                .iter()
                .map(|entry| {
                    json!({
                        "repo": serde_json::to_value(&entry.repo).unwrap_or(Value::Null),
                        "pin": entry.pin,
                    })
                })
                .collect();
            value_outcome(Value::Array(mapped))
        }
        "cacheKey" => serialize_outcome(
            offing::port::fleet::cache::fleet_cache_key(&strings(input, "parts"))
                .map_err(|error| error.message)?,
        ),
        "rateLimit" => {
            let mut response =
                HttpResponse::new(input.get("status").and_then(Value::as_u64).unwrap_or(0) as u16);
            if let Some(headers) = input.get("headers").and_then(Value::as_object) {
                for (key, value) in headers {
                    if let Some(text) = value.as_str() {
                        response = response.header(key, text);
                    }
                }
            }
            let delay = offing::port::fleet::http::fleet_rate_limit_delay(
                &response,
                input.get("now").and_then(Value::as_f64),
            );
            value_outcome(json!(delay))
        }
        "remoteValidation" => match string(input, "fn")? {
            "validRepositoryPath" => value_outcome(json!(
                offing::port::fleet::remote::valid_repository_path(string(input, "value")?)
            )),
            "validCommit" => value_outcome(json!(offing::port::fleet::remote::valid_commit(
                string(input, "value")?
            ))),
            "gitlabBase" => {
                match offing::port::fleet::remote::gitlab_base(string(input, "value")?) {
                    Ok(url) => value_outcome(json!({
                        "ok": true,
                        "value": {
                            "href": url.href(),
                            "pathname": url.pathname,
                            "origin": url.origin(),
                            "hostname": url.hostname(),
                        },
                    })),
                    Err(error) => value_outcome(json!({
                        "ok": false,
                        "error": {
                            "name": "Error",
                            "message": error.message,
                        },
                    })),
                }
            }
            "githubToken" => {
                let token = offing::port::fleet::remote::github_fleet_token(
                    input.get("env").unwrap_or(&Value::Null),
                )
                .map_err(|error| error.message)?;
                value_outcome(json!(token))
            }
            _ => Err("unknown remote validation function".into()),
        },
        "remoteHost" => {
            let routes = input
                .get("routes")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let requests = Arc::new(Mutex::new(Vec::new()));
            let transport = make_transport(&routes, requests.clone());
            let options = RemoteOptions {
                api: input.get("api").and_then(Value::as_str).map(str::to_owned),
                origin: input
                    .get("origin")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                transport: Some(transport),
                wait: Some(Arc::new(|_| {})),
                now: None,
            };
            let provider = string(input, "provider")?;
            let token = input.get("token").and_then(Value::as_str);
            let host_result = if provider == "gitlab" {
                offing::port::fleet::remote::gitlab_fleet_host(
                    string(input, "url")?,
                    token,
                    options,
                )
            } else {
                offing::port::fleet::remote::github_fleet_host(token, options)
            };
            let outcome = match host_result {
                Err(error) => {
                    let mut object = Map::new();
                    object.insert("ok".into(), Value::Bool(false));
                    object.insert(
                        "error".into(),
                        json!({"name": "Error", "message": error.message}),
                    );
                    object
                }
                Ok(host) => {
                    let action = string(input, "action")?;
                    let result: Result<Value, FleetHostError> = match action {
                        "list" => host
                            .list_repositories(string(input, "namespace")?)
                            .and_then(|repos| {
                                serde_json::to_value(repos)
                                    .map_err(|error| FleetHostError::new(error.to_string()))
                            }),
                        "readRepository" => match host.read_repository(string(input, "name")?) {
                            Some(result) => result.and_then(|repo| {
                                serde_json::to_value(repo)
                                    .map_err(|error| FleetHostError::new(error.to_string()))
                            }),
                            None => Err(FleetHostError::new("missing method")),
                        },
                        "resolveWorkflowRef" => {
                            match host
                                .resolve_workflow_ref(string(input, "name")?, string(input, "ref")?)
                            {
                                Some(result) => result.map(Value::String),
                                None => Err(FleetHostError::new("missing method")),
                            }
                        }
                        "branchHead" => match serde_json::from_value::<FleetRepository>(
                            input.get("repo").cloned().unwrap_or(Value::Null),
                        ) {
                            Ok(repo) => host.read_default_branch_head(&repo).map(Value::String),
                            Err(error) => Err(FleetHostError::new(error.to_string())),
                        },
                        _ => Err(FleetHostError::new("unknown action")),
                    };
                    let mut object = Map::new();
                    match result {
                        Ok(value) => {
                            object.insert("ok".into(), Value::Bool(true));
                            object.insert("value".into(), value);
                        }
                        Err(error) => {
                            object.insert("ok".into(), Value::Bool(false));
                            object.insert(
                                "error".into(),
                                json!({"name": "Error", "message": error.message}),
                            );
                        }
                    }
                    object
                }
            };
            let mut object = outcome;
            object.insert(
                "requests".into(),
                Value::Array(requests.lock().unwrap().clone()),
            );
            value_outcome(Value::Object(object))
        }
        "topologyParse" => {
            let parsed = offing::port::fleet::rollout::topology::parse_rollout_workflow(string(
                input, "source",
            )?);
            value_outcome(
                parsed
                    .map(|workflow| normalize_workflow(&workflow))
                    .unwrap_or(Value::Null),
            )
        }
        "topologyResolve" => {
            let mut tree = WorkflowTree::new();
            if let Some(entries) = input.get("tree").and_then(Value::as_object) {
                for (path, source) in entries {
                    let workflow = source
                        .as_str()
                        .and_then(offing::port::fleet::rollout::topology::parse_rollout_workflow);
                    tree.insert(path.clone(), workflow);
                }
            }
            let root_value = input.get("root").unwrap_or(&Value::Null);
            let root = WorkflowLocation {
                repository: string(root_value, "repository")?.to_owned(),
                commit: string(root_value, "commit")?.to_owned(),
                path: String::new(),
            };
            let reader_value = input.get("reader").unwrap_or(&Value::Null);
            let mut trees = HashMap::new();
            if let Some(map) = reader_value.get("trees").and_then(Value::as_object) {
                for (key, value) in map {
                    if let Some(paths) = value.as_object() {
                        trees.insert(
                            key.clone(),
                            paths
                                .iter()
                                .map(|(path, source)| (path.clone(), source.clone()))
                                .collect(),
                        );
                    }
                }
            }
            let refs = reader_value
                .get("refs")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect();
            let reader = FixtureReader {
                trees,
                refs,
                has_resolver: reader_value.get("hasResolver").and_then(Value::as_bool)
                    == Some(true),
                cache: Mutex::new(HashMap::new()),
            };
            let topology = offing::port::fleet::rollout::topology::resolve_topology(
                &root,
                &tree,
                &reader,
                input.get("maxDepth").and_then(Value::as_f64).unwrap_or(9.0),
            )
            .map_err(|error| error.message)?;
            value_outcome(json!({
                "installations": serde_json::to_value(&topology.installations)
                    .map_err(|error| error.to_string())?,
                "issues": topology.issues.into_iter().collect::<Vec<_>>(),
            }))
        }
        "rolloutPlan" => {
            let proposals = input
                .get("proposals")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let result = offing::port::fleet::rollout::plan::plan_rollout(
                input.get("inventory").unwrap_or(&Value::Null),
                input.get("options").unwrap_or(&Value::Null),
                |request| {
                    let repository = request
                        .get("repository")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    match proposals.get(repository) {
                        Some(Value::String(flag)) if flag == "throw" => {
                            Err(JsError::error("proposal failed"))
                        }
                        Some(value) => Ok(value.clone()),
                        None => Err(JsError::error("missing proposal")),
                    }
                },
            );
            match result {
                Ok(value) => value_outcome(json!({"ok": true, "value": value})),
                Err(error) => value_outcome(json!({
                    "ok": false,
                    "error": {"name": "Error", "message": error.message},
                })),
            }
        }
        "rolloutCheck" => {
            let heads: HashMap<String, String> = input
                .get("heads")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|(key, value)| value.as_str().map(|text| (key, text.to_owned())))
                .collect();
            result_value(offing::port::fleet::rollout::plan::check_wave(
                input.get("wave").unwrap_or(&Value::Null),
                &heads,
                &strings(input, "failures"),
                input
                    .get("maxFailures")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0),
            ))
        }
        "rolloutInventory" => {
            let host = Arc::new(FixtureHost::new(input.clone()));
            let host_trait: Arc<dyn FleetHost> = host.clone();
            let result = offing::port::fleet::rollout::inventory::inventory_rollout(
                host_trait,
                string(input, "namespace")?,
                input.get("options").unwrap_or(&json!({})),
            );
            let mut object = Map::new();
            match result {
                Ok(value) => {
                    object.insert("ok".into(), Value::Bool(true));
                    object.insert("value".into(), value);
                }
                Err(error) => {
                    object.insert("ok".into(), Value::Bool(false));
                    object.insert(
                        "error".into(),
                        json!({"name": "Error", "message": error.message}),
                    );
                }
            }
            let mut calls = host.fetches.lock().unwrap().clone();
            calls.sort_by(|left, right| {
                let key = |value: &Value| {
                    format!(
                        "{}@{}",
                        value.get("name").and_then(Value::as_str).unwrap_or(""),
                        value.get("commit").and_then(Value::as_str).unwrap_or("")
                    )
                };
                key(left).cmp(&key(right))
            });
            object.insert("fetchCalls".into(), Value::Array(calls));
            value_outcome(Value::Object(object))
        }
        "campaignBoard" => value_outcome(
            offing::port::campaign_board::model::campaign_board(
                input.get("state").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?,
        ),
        "campaignHelpers" => {
            let row = input.get("row").unwrap_or(&Value::Null);
            if string(input, "fn")? == "branch" {
                serialize_outcome(offing::port::campaign::document::campaign_branch(
                    string(input, "id")?,
                    row,
                ))
            } else {
                value_outcome(json!(offing::port::campaign::document::publication_url(
                    row
                )))
            }
        }
        "campaignDocument" => {
            let directory = temporary_directory("campaign")?;
            let path =
                std::path::Path::new(&directory).join(if string(input, "kind")? == "campaign" {
                    "input.yml"
                } else {
                    "input.json"
                });
            if input.get("missing").and_then(Value::as_bool) != Some(true)
                && let Some(text) = input.get("text").and_then(Value::as_str)
            {
                std::fs::write(&path, text).map_err(|error| error.to_string())?;
            }
            let path_text = path.to_string_lossy().into_owned();
            let result = match string(input, "kind")? {
                "campaign" => offing::port::campaign::document::read_campaign(&path_text),
                "state" => offing::port::campaign::document::read_campaign_state(&path_text),
                _ => offing::port::campaign::document::read_campaign_fleet(&path_text),
            };
            let _ = std::fs::remove_dir_all(&directory);
            result_value(result)
        }
        "autopilotState" => {
            let mut run = match offing::port::autopilot::state::start_run(
                input.get("mode").unwrap_or(&Value::Null),
            ) {
                Ok(run) => run,
                Err(error) => {
                    return value_outcome(json!({
                        "ok": false,
                        "error": error_object(&error),
                    }));
                }
            };
            for step in input
                .get("steps")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                if let Err(error) = offing::port::autopilot::state::advance_run(&mut run, &step) {
                    return value_outcome(json!({
                        "ok": false,
                        "error": error_object(&error),
                    }));
                }
            }
            value_outcome(json!({"ok": true, "value": run}))
        }
        "agentMakeResult" => {
            let files: Option<Vec<String>> = input
                .get("filesTouched")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                });
            result_value(offing::port::agent_drivers::contract::make_result(
                input.get("driver").unwrap_or(&Value::Null),
                input.get("output").unwrap_or(&Value::Null),
                files.as_deref(),
                input.get("usage"),
                input.get("turns").and_then(Value::as_f64),
            ))
        }
        "agentMetrics" => result_value(offing::port::agent_drivers::usage::read_metrics(
            string(input, "name")?,
            string(input, "stdout")?,
        )),
        "agentTruncate" => serialize_outcome(
            offing::port::agent_drivers::process::truncate(string(input, "value")?)
                .map_err(|error| error.message)?,
        ),
        "agentProcess" => {
            let options = input.get("options").cloned().unwrap_or(Value::Null);
            let result = if input.get("shell").and_then(Value::as_bool) == Some(true) {
                offing::port::agent_drivers::process::run_shell(string(input, "command")?, &options)
            } else {
                offing::port::agent_drivers::process::run_process(
                    string(input, "executable")?,
                    &strings(input, "args"),
                    &options,
                    false,
                )
            };
            result_value(result)
        }
        "agentCommand" => {
            use offing::port::agent_drivers::command::CommandAgent;
            use offing::port::agent_drivers::contract::AgentDriver;
            let root = temporary_directory("command")?;
            let cwd = std::path::Path::new(&root).join("checkout");
            std::fs::create_dir_all(&cwd).map_err(|error| error.to_string())?;
            std::fs::write(cwd.join("example.txt"), "before\n")
                .map_err(|error| error.to_string())?;
            let driver = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/spec/agent-driver/example/driver.mjs");
            let command = format!("node \"{}\"", driver.to_string_lossy());
            let captured = Arc::new(Mutex::new(Value::Null));
            let captured_runner = captured.clone();
            let runner: Arc<offing::port::agent_drivers::command::ProcessRunner> =
                Arc::new(move |command, options| {
                    let result = offing::port::agent_drivers::process::run_shell(command, options);
                    if let Ok(output) = &result {
                        *captured_runner.lock().unwrap() = output.clone();
                    }
                    result
                });
            let agent = CommandAgent::create_with(
                &json!({
                    "command": command,
                    "requireResult": input.get("requireResult").and_then(Value::as_bool) == Some(true),
                }),
                Some(runner),
            );
            let run_input = json!({
                "worktreePath": cwd.to_string_lossy(),
                "allowedPaths": input.get("allowedPaths").cloned().unwrap_or_else(|| json!([])),
                "prompt": input.get("prompt").cloned().unwrap_or(Value::Null),
                "timeoutMs": input.get("timeoutMs").cloned().unwrap_or(Value::Null),
            });
            let outcome = agent.run(&run_input);
            let file = std::fs::read_to_string(cwd.join("example.txt"))
                .map_err(|error| error.to_string())?;
            let mut entries: Vec<String> = std::fs::read_dir(&cwd)
                .map_err(|error| error.to_string())?
                .map(|entry| {
                    entry
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .map_err(|error| error.to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;
            entries.sort();
            let _ = std::fs::remove_dir_all(&root);
            let output = match outcome {
                Ok(output) => output,
                Err(error) => {
                    let driver_output = captured.lock().unwrap().clone();
                    return Err(format!("{}; driver output: {driver_output}", error.message));
                }
            };
            value_outcome(json!({"output": output, "file": file, "entries": entries}))
        }
        "forecastRepository" => {
            let result: ScanResult =
                serde_json::from_value(input.get("result").cloned().unwrap_or(Value::Null))
                    .map_err(|error| error.to_string())?;
            result_value(offing::port::forecast::build_repository_forecast(
                &result,
                input.get("months").and_then(Value::as_f64).unwrap_or(12.0),
                input.get("minimum"),
            ))
        }
        "receipt" => {
            let before: offing::types::ScanResult =
                serde_json::from_value(input.get("before").cloned().unwrap_or(Value::Null))
                    .map_err(|error| error.to_string())?;
            let after: offing::types::ScanResult =
                serde_json::from_value(input.get("after").cloned().unwrap_or(Value::Null))
                    .map_err(|error| error.to_string())?;
            let verification = input.get("verification").cloned().unwrap_or(Value::Null);
            let boundary = offing::port::receipt::FixVerification {
                resolved: serde_json::from_value(
                    verification.get("resolved").cloned().unwrap_or(Value::Null),
                )
                .map_err(|error| error.to_string())?,
                remaining: serde_json::from_value(
                    verification
                        .get("remaining")
                        .cloned()
                        .unwrap_or(Value::Null),
                )
                .map_err(|error| error.to_string())?,
                introduced: serde_json::from_value(
                    verification
                        .get("introduced")
                        .cloned()
                        .unwrap_or(Value::Null),
                )
                .map_err(|error| error.to_string())?,
                commands: verification
                    .get("commands")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            };
            result_value(offing::port::receipt::build_receipt_with(
                &before,
                &after,
                input.get("options"),
                move |_, _| Ok(boundary.clone()),
            ))
        }
        "proofSummary" => result_value(
            offing::port::proof::document::check_summary(
                input.get("proof").unwrap_or(&Value::Null),
            )
            .map(|()| Value::String("ok".into())),
        ),
        "proofLogs" => {
            let logs = offing::port::proof::document::log_evidence(
                input.get("proof").unwrap_or(&Value::Null),
            )
            .map(|entries| {
                Value::Array(
                    entries
                        .into_iter()
                        .map(|(sha, label)| json!({"sha256": sha, "label": label}))
                        .collect(),
                )
            });
            result_value(logs)
        }
        "proofPublish" => {
            let logs: HashMap<String, String> = input
                .get("logs")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|(key, value)| value.as_str().map(|text| (key, text.to_owned())))
                .collect();
            let secret_env = strings(input, "secretEnv");
            result_value(
                offing::port::proof::publish::prepare_proof_publication(
                    input.get("proof").unwrap_or(&Value::Null),
                    &logs,
                    input.get("env").unwrap_or(&Value::Null),
                    &secret_env,
                )
                .map(|value| Value::Object(value.as_object().cloned().unwrap_or_default())),
            )
        }
        "policyReference" => {
            match offing::port::fleet_policy::reference::parse_policy_reference(string(
                input, "source",
            )?) {
                Ok(value) => value_outcome(json!({
                    "ok": true,
                    "value": value.map(|reference| serde_json::to_value(reference).unwrap_or(Value::Null)),
                })),
                Err(error) => value_outcome(json!({
                    "ok": false,
                    "error": error_object(&error),
                })),
            }
        }
        "policyRemote" => {
            let reference = match offing::port::fleet_policy::reference::parse_policy_reference(
                string(input, "source")?,
            ) {
                Ok(Some(reference)) => reference,
                Ok(None) => return Err("policy reference was local".into()),
                Err(error) => {
                    return value_outcome(json!({
                        "ok": false,
                        "error": error_object(&error),
                        "requests": [],
                        "hostCalls": [],
                    }));
                }
            };
            let routes = input
                .get("routes")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let requests = Arc::new(Mutex::new(Vec::new()));
            let transport = make_transport(&routes, requests.clone());
            let host_files = input
                .get("hostFiles")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let host = PolicyHost {
                files: host_files,
                reference_path: reference.path.clone(),
                calls: Mutex::new(Vec::new()),
            };
            let env = input.get("env").cloned().unwrap_or_else(|| json!({}));
            let result = offing::port::fleet_policy::remote::fetch_remote_policy(
                &reference,
                Some(transport),
                &env,
                Some(&host),
            );
            let mut object = Map::new();
            match result {
                Ok(value) => {
                    object.insert("ok".into(), Value::Bool(true));
                    object.insert("value".into(), value);
                }
                Err(error) => {
                    object.insert("ok".into(), Value::Bool(false));
                    object.insert("error".into(), error_object(&error));
                }
            }
            object.insert(
                "requests".into(),
                Value::Array(requests.lock().unwrap().clone()),
            );
            object.insert(
                "hostCalls".into(),
                Value::Array(host.calls.lock().unwrap().clone()),
            );
            value_outcome(Value::Object(object))
        }
        _ => Err(format!("unknown fleet recording op {op}")),
    }
}

#[test]
fn replays_fleet_fixtures_against_the_typescript_recording() {
    replay(RECORDING, run).unwrap();
}

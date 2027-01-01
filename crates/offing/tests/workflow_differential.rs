use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use offing::differential::{Outcome, replay};
use offing::port::action_tree::{ActionTreeApi, ActionTreeSource, action_tree_detector_analyze};
use offing::port::detectors::container::image_lifecycle::{
    ImageReference, image_lifecycle, image_reference, load_image_rules,
};
use offing::port::detectors::container::os_packages::{
    Distribution, distribution_rule, image_distribution, judge_dockerfile_packages,
    judge_installed_packages, load_distribution_data,
};
use offing::port::detectors::container::package_claims::{
    ClaimVerdict, PackageFacts, package_claim_verdict,
};
use offing::port::detectors::container::parse_compose::parse_compose;
use offing::port::detectors::container::parse_devcontainer::parse_devcontainer;
use offing::port::detectors::container::parse_dockerfile::{
    logical_lines, parse_dockerfile, parse_dockerfile_build,
};
use offing::port::detectors::container::parse_manifest::parse_manifest_images;
use offing::port::detectors::container::rootfs::{
    parse_go_version, parse_java_release, parse_node_version_header, parse_os_release, read_rootfs,
};
use offing::port::detectors::container::rpmdb::parse_rpm_database;
use offing::port::detectors::database::parse_compose::parse_database_compose;
use offing::port::detectors::github_actions::{
    GitHubActionsDetector, action_rule_index, load_sha_registry_with, matching_action_rule,
    parse_action_references,
};
use offing::port::detectors::github_actions_node::{
    SetupRuntime, classify_node_version, setup_node_versions, setup_runtime_versions,
};
use offing::port::detectors::github_actions_reference::{resolve_reference, with_comment_version};
use offing::port::detectors::github_actions_run_commands::shell_commands;
use offing::port::detectors::github_actions_run_steps::{command_versions, docker_image};
use offing::port::detectors::github_actions_runtime::action_runtime;
use offing::port::detectors::github_actions_workflow_commands::{
    commands_on_line, workflow_command_findings, workflow_run_lines, workflow_run_scripts,
};
use offing::port::job_deadlines::with_job_deadlines;
use offing::port::lineage::index::{
    DigestTags, ImageLineage, build_image_lineage, repository_lineage,
};
use offing::port::lineage::inputs::{LineageInputs, read_lineage_inputs};
use offing::port::lineage::registry::{
    RegistryClient, RegistryRequest, RegistryResponse, resolve_lineage_digests,
};
use offing::port::lineage::render::{render_lineage_mermaid, render_lineage_text};
use offing::port::required::{CoreResult, JsError};
use offing::types::{DetectorContext, ScanResult};
use serde::Serialize;
use serde_json::{Map, Value, json};

const WORKFLOW: &str = include_str!("../../../rust/module-cases/workflow-detectors.json");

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

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn error_outcome(error: JsError) -> Result<Outcome, String> {
    Ok(Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    })
}

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn option_outcome<T: Serialize>(value: Option<T>) -> Result<Outcome, String> {
    match value {
        Some(value) => value_outcome(value),
        None => Ok(Outcome::Undefined),
    }
}

fn result_value<T: Serialize>(result: CoreResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => error_outcome(error),
    }
}

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "offing-workflow-{label}-{}-{id}",
        std::process::id()
    ))
}

fn decode_base64(text: &str) -> Vec<u8> {
    let mut values = Vec::new();
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        };
        if let Some(value) = value {
            values.push(value);
        }
    }
    let mut output = Vec::new();
    let mut index = 0usize;
    while index + 4 <= values.len() {
        let a = values[index];
        let b = values[index + 1];
        let c = values[index + 2];
        let d = values[index + 3];
        output.push((a << 2) | (b >> 4));
        output.push((b << 4) | (c >> 2));
        output.push((c << 6) | d);
        index += 4;
    }
    let remaining = values.len() - index;
    if remaining >= 2 {
        let a = values[index];
        let b = values[index + 1];
        output.push((a << 2) | (b >> 4));
        if remaining == 3 {
            let c = values[index + 2];
            output.push((b << 4) | (c >> 2));
        }
    }
    output
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let a = bytes[index];
        let b = bytes.get(index + 1).copied();
        let c = bytes.get(index + 2).copied();
        out.push(TABLE[(a >> 2) as usize] as char);
        out.push(TABLE[(((a & 3) << 4) | (b.unwrap_or(0) >> 4)) as usize] as char);
        if b.is_some() {
            out.push(
                TABLE[(((b.unwrap_or(0) & 15) << 2) | (c.unwrap_or(0) >> 6)) as usize] as char,
            );
        } else {
            out.push('=');
        }
        if c.is_some() {
            out.push(TABLE[(c.unwrap_or(0) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        index += 3;
    }
    out
}

struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(label: &str) -> Self {
        let path = temp_dir(label);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }
    fn path(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
    fn from_files(label: &str, files: Option<&Value>) -> Self {
        let repo = Self::new(label);
        if let Some(map) = files.and_then(Value::as_object) {
            for (name, contents) in map {
                let full = repo.path.join(name);
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                let bytes = match contents {
                    Value::String(text) => text.as_bytes().to_vec(),
                    Value::Object(object) => object
                        .get("base64")
                        .and_then(Value::as_str)
                        .map(decode_base64)
                        .unwrap_or_default(),
                    _ => continue,
                };
                std::fs::write(full, bytes).unwrap();
            }
        }
        repo
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn files_repo(label: &str, input: &Value) -> TempRepo {
    TempRepo::from_files(label, input.get("files"))
}

struct TestActionTreeApi {
    actions: HashMap<String, String>,
    fail: bool,
}

impl ActionTreeApi for TestActionTreeApi {
    fn api_get(&mut self, path: &str) -> CoreResult<Option<Value>> {
        if self.fail {
            return Err(JsError::error(format!(
                "GitHub API GET {path} failed with 403"
            )));
        }
        let without_query = path.split('?').next().unwrap_or(path);
        let parts: Vec<&str> = without_query
            .split('/')
            .filter(|part| !part.is_empty())
            .collect();
        // repos, owner, repo, kind, ...
        if parts.len() < 4 || parts[0] != "repos" {
            return Ok(None);
        }
        let key = format!("{}/{}", parts[1], parts[2]);
        let Some(action) = self.actions.get(&key) else {
            return Ok(None);
        };
        match parts[3] {
            "commits" => {
                let reference = parts.get(4).copied().unwrap_or("");
                let sha = if reference.len() == 40
                    && reference.chars().all(|ch| ch.is_ascii_hexdigit())
                {
                    reference.to_lowercase()
                } else {
                    "a".repeat(40)
                };
                Ok(Some(json!({"sha": sha})))
            }
            "contents" => {
                let name = parts.last().copied().unwrap_or("");
                if name == "action.yml" || name == "action.yaml" {
                    Ok(Some(json!({"content": encode_base64(action.as_bytes())})))
                } else {
                    Ok(None)
                }
            }
            _ => Ok(None),
        }
    }
}

struct MockRegistryClient {
    responses: Vec<Value>,
}

fn url_parts(url: &str) -> (String, String, HashMap<String, String>) {
    let (origin, rest) = match url.split_once("://") {
        Some((scheme, rest)) => {
            let slash = rest
                .find('/')
                .map(|index| index + scheme.len() + 3)
                .unwrap_or(url.len());
            (url[..slash].trim_end_matches('/').to_owned(), &url[slash..])
        }
        None => (String::new(), url),
    };
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut params = HashMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let decode = |text: &str| {
            let mut out = String::new();
            let bytes = text.as_bytes();
            let mut index = 0;
            while index < bytes.len() {
                if bytes[index] == b'%'
                    && index + 2 < bytes.len() + 1
                    && let Ok(byte) =
                        u8::from_str_radix(&text[index + 1..(index + 3).min(text.len())], 16)
                {
                    out.push(byte as char);
                    index += 3;
                    continue;
                }
                out.push(bytes[index] as char);
                index += 1;
            }
            out
        };
        params.insert(decode(key), decode(value));
    }
    let path = if path.is_empty() {
        "/".to_owned()
    } else {
        path.to_owned()
    };
    (origin, path, params)
}

impl RegistryClient for MockRegistryClient {
    fn request(&mut self, request: &RegistryRequest) -> Result<RegistryResponse, String> {
        let (origin, path, params) = url_parts(&request.url);
        for candidate in &self.responses {
            if let Some(method) = candidate.get("method").and_then(Value::as_str)
                && !method.eq_ignore_ascii_case(&request.method)
            {
                continue;
            }
            if let Some(expected_origin) = candidate.get("origin").and_then(Value::as_str)
                && expected_origin != origin
            {
                continue;
            }
            if let Some(expected_path) = candidate.get("path").and_then(Value::as_str)
                && expected_path != path
            {
                continue;
            }
            let period = candidate.get("period").and_then(Value::as_str);
            if period == Some("first") && params.get("page").map(String::as_str) != Some("1") {
                continue;
            }
            if period == Some("later") && params.get("page").map(String::as_str) == Some("1") {
                continue;
            }
            if let Some(query) = candidate.get("query").and_then(Value::as_object)
                && query.iter().any(|(key, value)| {
                    let expected = value.as_str().unwrap_or("");
                    params.get(key).map(String::as_str) != Some(expected)
                })
            {
                continue;
            }
            let status = candidate
                .get("status")
                .and_then(Value::as_u64)
                .unwrap_or(200) as u16;
            let mut headers = HashMap::new();
            if let Some(map) = candidate.get("headers").and_then(Value::as_object) {
                for (key, value) in map {
                    if let Some(value) = value.as_str() {
                        headers.insert(key.clone(), value.to_owned());
                    }
                }
            }
            let body = if let Some(json) = candidate.get("json") {
                Some(serde_json::to_string(json).unwrap().into_bytes())
            } else {
                candidate
                    .get("body")
                    .and_then(Value::as_str)
                    .map(|text| text.as_bytes().to_vec())
            };
            return Ok(RegistryResponse {
                ok: (200..300).contains(&status),
                status,
                headers,
                body,
            });
        }
        Ok(RegistryResponse {
            ok: false,
            status: 404,
            headers: HashMap::new(),
            body: None,
        })
    }
}

fn cached_image_rules()
-> Result<offing::port::detectors::container::image_lifecycle::ImageRules, String> {
    static RULES: std::sync::OnceLock<
        Result<offing::port::detectors::container::image_lifecycle::ImageRules, String>,
    > = std::sync::OnceLock::new();
    RULES
        .get_or_init(|| load_image_rules().map_err(|error| error.message))
        .clone()
}

fn cached_distribution_data()
-> Result<offing::port::detectors::container::os_packages::DistributionData, String> {
    static DATA: std::sync::OnceLock<
        Result<offing::port::detectors::container::os_packages::DistributionData, String>,
    > = std::sync::OnceLock::new();
    DATA.get_or_init(|| load_distribution_data().map_err(|error| error.message))
        .clone()
}

fn parse_distribution(value: &str) -> Result<Distribution, String> {
    match value {
        "debian" => Ok(Distribution::Debian),
        "ubuntu" => Ok(Distribution::Ubuntu),
        "alpine" => Ok(Distribution::Alpine),
        "redhat" => Ok(Distribution::Redhat),
        other => Err(format!("unknown distribution {other}")),
    }
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    match text(input, "op")? {
        "parseDockerfile" => value_outcome(parse_dockerfile(text(input, "text")?)),
        "logicalLines" => value_outcome(logical_lines(text(input, "text")?)),
        "parseDockerfileBuild" => value_outcome(parse_dockerfile_build(
            text(input, "text")?,
            input.get("resolveDefaults").and_then(Value::as_bool) != Some(false),
        )),
        "parseCompose" => result_value(parse_compose(text(input, "text")?)),
        "parseDatabaseCompose" => result_value(parse_database_compose(text(input, "text")?)),
        "parseDevcontainer" => result_value(parse_devcontainer(text(input, "text")?)),
        "parseManifestImages" => result_value(parse_manifest_images(text(input, "text")?)),
        "imageReference" => option_outcome(image_reference(text(input, "value")?)),
        "imageLifecycle" => {
            let rules = cached_image_rules()?;
            let Some(image) = image_reference(text(input, "value")?) else {
                return Err("invalid image reference in lifecycle case".into());
            };
            result_value(image_lifecycle(&image, &rules))
        }
        "imageDistribution" => {
            let Some(image) = image_reference(text(input, "value")?) else {
                return Ok(Outcome::Undefined);
            };
            option_outcome(image_distribution(&image).map(|value| value.as_str().to_owned()))
        }
        "distributionRule" => {
            let data = cached_distribution_data()?;
            let distribution = parse_distribution(text(input, "distribution")?)?;
            option_outcome(distribution_rule(
                &data.rules,
                distribution,
                text(input, "name")?,
                text(input, "version")?,
            ))
        }
        "judgeDockerfilePackages" => {
            let data = cached_distribution_data()?;
            result_value(judge_dockerfile_packages(
                text(input, "contents")?,
                text(input, "path")?,
                &data,
            ))
        }
        "judgeInstalledPackages" => {
            let repo = files_repo("installed", input);
            let snapshot = read_rootfs(&repo.path());
            let (packages, os_release) = match snapshot {
                Some(snapshot) => (
                    snapshot.packages.unwrap_or(offing::port::detectors::container::package_database::RootfsPackageDatabase {
                        installed: Vec::new(),
                        unread: Vec::new(),
                    }),
                    snapshot.os_release,
                ),
                None => (
                    offing::port::detectors::container::package_database::RootfsPackageDatabase {
                        installed: Vec::new(),
                        unread: Vec::new(),
                    },
                    None,
                ),
            };
            let data = cached_distribution_data()?;
            result_value(judge_installed_packages(
                &packages,
                os_release.as_ref(),
                &data,
            ))
        }
        "packageClaimVerdict" => {
            let claims = input
                .get("claims")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let facts: PackageFacts =
                serde_json::from_value(input.get("facts").cloned().unwrap_or(Value::Null))
                    .map_err(|error| error.to_string())?;
            match package_claim_verdict(&claims, &facts) {
                Ok(ClaimVerdict::Undefined) => Ok(Outcome::Undefined),
                Ok(ClaimVerdict::Supported) => Ok(Outcome::Value { value: Value::Null }),
                Ok(ClaimVerdict::Finding(value)) => Ok(Outcome::Value {
                    value: normalize(value),
                }),
                Err(error) => error_outcome(error),
            }
        }
        "parseRpmDatabase" => {
            let bytes = decode_base64(text(input, "base64")?);
            value_outcome(parse_rpm_database(&bytes))
        }
        "parseOsRelease" => option_outcome(parse_os_release(text(input, "text")?)),
        "parseNodeVersionHeader" => option_outcome(parse_node_version_header(text(input, "text")?)),
        "parseGoVersion" => option_outcome(parse_go_version(text(input, "text")?)),
        "parseJavaRelease" => option_outcome(parse_java_release(text(input, "text")?)),
        "readRootfs" => {
            let repo = files_repo("rootfs", input);
            match read_rootfs(&repo.path()) {
                Some(snapshot) => value_outcome(snapshot),
                None => Ok(Outcome::Value { value: Value::Null }),
            }
        }
        "githubActions.analyze" => {
            let repo = files_repo("actions", input);
            let root = repo.path();
            let context = DetectorContext {
                root: root.clone(),
                scanned_at: None,
            };
            match GitHubActionsDetector.analyze(&context) {
                Ok(value) => value_outcome(value),
                Err(error) => error_outcome(JsError {
                    message: error.message.replace(&root, "<root>").replace('\\', "/"),
                    ..error
                }),
            }
        }
        "githubActions.parseActionReferences" => {
            value_outcome(parse_action_references(text(input, "text")?))
        }
        "githubActions.actionRuleIndex" => {
            let rules = input
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            value_outcome(action_rule_index(&rules))
        }
        "githubActions.matchingActionRule" => {
            let rules = input
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            option_outcome(matching_action_rule(&rules, text(input, "version")?))
        }
        "githubActions.loadShaRegistry" => {
            let data = input
                .get("data")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let result = load_sha_registry_with(|file| {
                data.get(file)
                    .cloned()
                    .ok_or_else(|| JsError::error(format!("missing {file}")))
            });
            match result {
                Ok(map) => {
                    let mut output = Map::new();
                    for (action, versions) in map {
                        let mut entries = Map::new();
                        for (sha, version) in versions {
                            entries.insert(sha, Value::String(version));
                        }
                        output.insert(action, Value::Object(entries));
                    }
                    Ok(Outcome::Value {
                        value: normalize(Value::Object(output)),
                    })
                }
                Err(error) => error_outcome(error),
            }
        }
        "githubActions.reference" => {
            let function = text(input, "fn")?;
            match function {
                "withCommentVersion" => value_outcome(with_comment_version(
                    text(input, "comment")?,
                    text(input, "version")?,
                )),
                "resolveReference" => {
                    let versions = input.get("versions").and_then(Value::as_object).map(|map| {
                        map.iter()
                            .filter_map(|(key, value)| {
                                value.as_str().map(|value| (key.clone(), value.to_owned()))
                            })
                            .collect::<HashMap<String, String>>()
                    });
                    option_outcome(resolve_reference(
                        text(input, "ref")?,
                        input.get("comment").and_then(Value::as_str),
                        versions.as_ref(),
                    ))
                }
                other => Err(format!("unknown reference function {other}")),
            }
        }
        "runSteps.shellCommands" => value_outcome(shell_commands(text(input, "script")?)),
        "runSteps.commandVersions" => {
            let words: Vec<String> = input
                .get("words")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let entries: Vec<Value> = command_versions(&words)
                .into_iter()
                .map(|entry| {
                    json!({
                        "component": entry.source.component,
                        "runtime": entry.source.runtime,
                        "registry": entry.source.registry,
                        "purl": entry.source.purl,
                        "value": entry.value,
                    })
                })
                .collect();
            value_outcome(entries)
        }
        "runSteps.dockerImage" => {
            let words: Vec<String> = input
                .get("words")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            option_outcome(docker_image(&words))
        }
        "workflow.commandsOnLine" => value_outcome(commands_on_line(text(input, "script")?)),
        "workflow.workflowRunLines" => value_outcome(workflow_run_lines(
            text(input, "contents")?,
            input.get("composite").and_then(Value::as_bool) == Some(true),
        )),
        "workflow.workflowRunScripts" => {
            value_outcome(workflow_run_scripts(text(input, "contents")?))
        }
        "workflow.workflowCommandFindings" => {
            let repo = files_repo("commands", input);
            result_value(workflow_command_findings(&repo.path(), None))
        }
        "node.setupNodeVersions" => value_outcome(setup_node_versions(text(input, "contents")?)),
        "node.setupRuntimeVersions" => {
            let runtime = match text(input, "runtime")? {
                "node" => SetupRuntime::Node,
                "python" => SetupRuntime::Python,
                other => return Err(format!("unknown runtime {other}")),
            };
            value_outcome(setup_runtime_versions(text(input, "contents")?, runtime))
        }
        "node.classifyNodeVersion" => value_outcome(classify_node_version(text(input, "value")?)),
        "runtime.actionRuntime" => match action_runtime(text(input, "contents")?) {
            Some(runtime) => value_outcome(json!({"node": runtime.node, "line": runtime.line})),
            None => Ok(Outcome::Undefined),
        },
        "actionTree.analyze" => {
            let repo = files_repo("action-tree", input);
            let actions = input
                .get("actions")
                .and_then(Value::as_object)
                .map(|map| {
                    map.iter()
                        .filter_map(|(key, value)| {
                            value.as_str().map(|value| (key.clone(), value.to_owned()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut api = TestActionTreeApi {
                actions,
                fail: input.get("fail").and_then(Value::as_bool) == Some(true),
            };
            let source = ActionTreeSource::new(
                Some(&format!("{}/cache", repo.path())),
                input.get("noCache").and_then(Value::as_bool) == Some(true),
            );
            let context = DetectorContext {
                root: repo.path(),
                scanned_at: None,
            };
            result_value(action_tree_detector_analyze(
                &GitHubActionsDetector,
                &context,
                &source,
                &mut api,
            ))
        }
        "jobDeadlines" => {
            let repo = files_repo("deadlines", input);
            let mut result_value_input = input
                .get("result")
                .cloned()
                .unwrap_or_else(|| Value::Object(Map::new()));
            if let Some(object) = result_value_input.as_object_mut() {
                object.insert("root".into(), Value::String(repo.path()));
            }
            let result: ScanResult =
                serde_json::from_value(result_value_input).map_err(|error| error.to_string())?;
            match with_job_deadlines(result) {
                Ok(result) => match result.jobs {
                    Some(jobs) => value_outcome(jobs),
                    None => Ok(Outcome::Value { value: Value::Null }),
                },
                Err(error) => error_outcome(error),
            }
        }
        "lineage.inputs" => {
            let repo = files_repo("lineage-inputs", input);
            result_value(read_lineage_inputs(&repo.path()))
        }
        "lineage.repository" => {
            let repo = files_repo("lineage", input);
            let result = match repository_lineage(&repo.path()) {
                Ok(result) => result,
                Err(error) => return error_outcome(error),
            };
            let text = render_lineage_text(&result);
            let mermaid = match render_lineage_mermaid(&result) {
                Ok(mermaid) => mermaid,
                Err(error) => return error_outcome(error),
            };
            value_outcome(json!({"result": result, "text": text, "mermaid": mermaid}))
        }
        "lineage.build" => {
            let repositories: Vec<LineageInputs> = serde_json::from_value(
                input
                    .get("repositories")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            )
            .map_err(|error| error.to_string())?;
            let rules = cached_image_rules()?;
            result_value(build_image_lineage(&repositories, &rules, None))
        }
        "lineage.registry" => {
            let sources: Vec<LineageInputs> =
                serde_json::from_value(input.get("sources").cloned().unwrap_or_else(|| json!([])))
                    .map_err(|error| error.to_string())?;
            let rules = match cached_image_rules() {
                Ok(rules) => rules,
                Err(error) => return error_outcome(JsError::error(error)),
            };
            let offline = match build_image_lineage(&sources, &rules, None) {
                Ok(result) => result,
                Err(error) => return error_outcome(error),
            };
            let mut client = MockRegistryClient {
                responses: input
                    .get("responses")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            };
            let tags = match resolve_lineage_digests(&offline, &mut client) {
                Ok(tags) => tags,
                Err(error) => return error_outcome(error),
            };
            let mut tags_json = Map::new();
            let mut tags_map = HashMap::new();
            for (key, value) in &tags {
                tags_json.insert(key.clone(), serde_json::to_value(value).unwrap());
                tags_map.insert(key.clone(), value.clone());
            }
            let result: ImageLineage = match build_image_lineage(&sources, &rules, Some(&tags_map))
            {
                Ok(result) => result,
                Err(error) => return error_outcome(error),
            };
            value_outcome(json!({"tags": tags_json, "result": result}))
        }
        other => Err(format!("unhandled workflow recording op {other}")),
    }
}

#[test]
fn replays_workflow_detector_module_recording() {
    replay(WORKFLOW, adapter).unwrap();
}

#[allow(dead_code)]
fn _unused(_: ImageReference, _: DigestTags) {}

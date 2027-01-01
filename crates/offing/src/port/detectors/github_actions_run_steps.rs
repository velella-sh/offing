//! Port of `src/detectors/github-actions-run-steps.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::detectors::container::image_lifecycle::ImageRules;
use crate::port::detectors::github_actions_images::judge_image;
use crate::port::detectors::github_actions_node::SetupNodeVersion;
use crate::port::detectors::github_actions_run_commands::shell_commands;
use crate::port::detectors::github_actions_setup::{RuntimeSource, judge_runtime_version};
use crate::port::detectors::github_actions_workflow_commands::{
    WorkflowRunScript, workflow_run_scripts,
};
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError};
use crate::types::{DetectorFinding, DetectorUnclassifiedReference, SourceLocation};

static RUBY_PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ruby-").unwrap());
static RUBY_PATCH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?p\d+$").unwrap());
static NODESOURCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:https?://)?(?:deb|rpm)\.nodesource\.com/setup_(\d+)(?:\.x)?$").unwrap()
});
static NON_SHELL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:python|node|perl|ruby)\b").unwrap());

fn node_runtime() -> RuntimeSource {
    RuntimeSource {
        component: String::new(),
        key: String::new(),
        runtime: "Node.js".into(),
        registry: "registry/nodejs.json".into(),
        purl: "pkg:generic/nodejs".into(),
        plain: None,
    }
}

fn python_runtime() -> RuntimeSource {
    RuntimeSource {
        component: String::new(),
        key: String::new(),
        runtime: "Python".into(),
        registry: "registry/python.json".into(),
        purl: "pkg:generic/python".into(),
        plain: None,
    }
}

fn ruby_plain(value: &str) -> String {
    let text = RUBY_PREFIX.replace(value, "").into_owned();
    RUBY_PATCH.replace(&text, "").into_owned()
}

fn ruby_runtime() -> RuntimeSource {
    RuntimeSource {
        component: String::new(),
        key: String::new(),
        runtime: "Ruby".into(),
        registry: "registry/ruby.json".into(),
        purl: "pkg:generic/ruby".into(),
        plain: Some(ruby_plain),
    }
}

struct Manager {
    runtime: RuntimeSource,
    verbs: &'static [&'static str],
    tool: Option<&'static str>,
    many: bool,
}

pub struct Version {
    pub source: RuntimeSource,
    pub value: String,
}

fn manager(name: &str) -> Option<Manager> {
    let node = || node_runtime();
    let python = || python_runtime();
    let ruby = || ruby_runtime();
    Some(match name {
        "nvm" | "fnm" => Manager {
            runtime: node(),
            verbs: &["install", "use"],
            tool: None,
            many: false,
        },
        "volta" => Manager {
            runtime: node(),
            verbs: &["install"],
            tool: Some("node@"),
            many: true,
        },
        "pyenv" => Manager {
            runtime: python(),
            verbs: &["install"],
            tool: None,
            many: true,
        },
        "rbenv" => Manager {
            runtime: ruby(),
            verbs: &["install"],
            tool: None,
            many: false,
        },
        "rvm" => Manager {
            runtime: ruby(),
            verbs: &["install", "use"],
            tool: None,
            many: false,
        },
        _ => return None,
    })
}

fn not_a_version(value: &str) -> bool {
    matches!(value, "default" | "system")
}

/// The versions one command installs or selects.
pub fn command_versions(words: &[String]) -> Vec<Version> {
    let name = words.first().map(String::as_str).unwrap_or("");
    let args = if words.is_empty() {
        &[][..]
    } else {
        &words[1..]
    };
    if name == "curl" || name == "wget" {
        let mut result = Vec::new();
        for word in args {
            if let Some(major) = NODESOURCE
                .captures(word)
                .and_then(|captures| captures.get(1))
            {
                let mut source = node_runtime();
                source.component = "the NodeSource script".into();
                result.push(Version {
                    source,
                    value: major.as_str().to_owned(),
                });
            }
        }
        return result;
    }
    let Some(manager) = manager(name) else {
        return Vec::new();
    };
    let verb = args.first().map(String::as_str).unwrap_or("");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    if !manager.verbs.contains(&verb) {
        return Vec::new();
    }
    let redirect = rest
        .iter()
        .position(|word| word.contains('<') || word.contains('>'))
        .unwrap_or(rest.len());
    let tool = manager.tool.unwrap_or("");
    let mut values: Vec<String> = rest[..redirect]
        .iter()
        .filter(|word| !word.starts_with('-') && !word.contains('`') && word.starts_with(tool))
        .map(|word| word[tool.len()..].to_owned())
        .filter(|value| !not_a_version(value))
        .collect();
    if !manager.many {
        values.truncate(1);
    }
    let mut source = manager.runtime.clone();
    source.component = format!("{name} {verb}");
    values
        .into_iter()
        .map(|value| Version {
            source: source.clone(),
            value,
        })
        .collect()
}

fn boolean_option(name: &str) -> bool {
    matches!(
        name,
        "rm" | "interactive"
            | "tty"
            | "detach"
            | "init"
            | "privileged"
            | "read-only"
            | "no-healthcheck"
            | "publish-all"
            | "quiet"
            | "oom-kill-disable"
    )
}

fn value_option(name: &str) -> bool {
    matches!(
        name,
        "add-host"
            | "attach"
            | "cap-add"
            | "cap-drop"
            | "cidfile"
            | "cpus"
            | "cpu-shares"
            | "device"
            | "dns"
            | "entrypoint"
            | "env"
            | "env-file"
            | "expose"
            | "gpus"
            | "group-add"
            | "health-cmd"
            | "hostname"
            | "ip"
            | "ipc"
            | "label"
            | "link"
            | "log-driver"
            | "log-opt"
            | "memory"
            | "memory-swap"
            | "mount"
            | "name"
            | "net"
            | "network"
            | "network-alias"
            | "pid"
            | "platform"
            | "publish"
            | "pull"
            | "restart"
            | "runtime"
            | "security-opt"
            | "shm-size"
            | "stop-signal"
            | "sysctl"
            | "tmpfs"
            | "ulimit"
            | "user"
            | "userns"
            | "volume"
            | "volumes-from"
            | "workdir"
    )
}

fn option_width(option: &str) -> Option<usize> {
    if let Some(rest) = option.strip_prefix("--") {
        if option.contains('=') {
            return Some(0);
        }
        let name = rest;
        if boolean_option(name) {
            return Some(0);
        }
        return value_option(name).then_some(1);
    }
    let flags: Vec<char> = option.chars().skip(1).collect();
    for (index, flag) in flags.iter().enumerate() {
        if "itdPq".contains(*flag) {
            continue;
        }
        if !"vepwumhlac".contains(*flag) {
            return None;
        }
        return Some(if index == flags.len() - 1 { 1 } else { 0 });
    }
    Some(0)
}

/// The image of a `docker run`. An unknown option may take a value, so the command is then left alone.
pub fn docker_image(words: &[String]) -> Option<String> {
    let name = words.first().map(String::as_str)?;
    if name != "docker" {
        return None;
    }
    let args = &words[1..];
    let run = if args.first().map(String::as_str) == Some("container") {
        1
    } else {
        0
    };
    if args.get(run).map(String::as_str) != Some("run") {
        return None;
    }
    let mut index = run + 1;
    while index < args.len() {
        let word = &args[index];
        if !word.starts_with('-') {
            return Some(word.clone());
        }
        let width = option_width(word)?;
        index += width + 1;
    }
    None
}

fn line_of(run: &WorkflowRunScript, offset: usize, text: &str, lines: &[&str]) -> usize {
    if run.literal {
        return run.line + 1 + offset;
    }
    let found = lines
        .iter()
        .enumerate()
        .position(|(index, line)| index + 1 >= run.line && line.contains(text));
    match found {
        Some(index) => index + 1,
        None => run.line,
    }
}

fn load_rules(
    cache: &mut HashMap<String, Vec<Value>>,
    source: &RuntimeSource,
) -> CoreResult<Vec<Value>> {
    if let Some(rules) = cache.get(&source.registry) {
        return Ok(rules
            .iter()
            .filter(|rule| {
                rule.get("purl").and_then(Value::as_str) == Some(source.purl.as_str())
                    && rule.get("usage").is_none_or(|value| value.is_null())
            })
            .cloned()
            .collect());
    }
    let document = load_data_file(&source.registry)?;
    let rules: Vec<Value> = document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    cache.insert(source.registry.clone(), rules.clone());
    Ok(rules
        .into_iter()
        .filter(|rule| {
            rule.get("purl").and_then(Value::as_str) == Some(source.purl.as_str())
                && rule.get("usage").is_none_or(|value| value.is_null())
        })
        .collect())
}

/// Judges the versions and images that literal commands of `run` scripts install or run.
pub fn judge_run_steps(
    contents: &str,
    path: &str,
    image_rules: &ImageRules,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    let lines: Vec<&str> = contents.split('\n').collect();
    let mut found: IndexMap<String, DetectorFinding> = IndexMap::new();
    let mut cache: HashMap<String, Vec<Value>> = HashMap::new();
    for run in workflow_run_scripts(contents) {
        if NON_SHELL.is_match(&run.shell) {
            continue;
        }
        for command in shell_commands(&run.script) {
            for version in command_versions(&command.words) {
                let rules = load_rules(&mut cache, &version.source)?;
                let line = line_of(&run, command.line, &version.value, &lines);
                let entry = SetupNodeVersion {
                    value: version.value.clone(),
                    line,
                    expression: version.value.contains('$'),
                    combinations: None,
                };
                let outcome = judge_runtime_version(&version.source, &entry, path, &rules)?;
                if let Some(finding) = outcome.finding {
                    found.insert(finding.id.clone(), finding);
                }
                if let Some(reason) = outcome.reason {
                    unclassified.push(DetectorUnclassifiedReference {
                        component: version.source.component.clone(),
                        reference: format!("{} {}", version.source.component, version.value),
                        reason,
                        location: SourceLocation {
                            path: path.to_owned(),
                            line: Some(line as f64),
                            column: None,
                            json_pointer: None,
                        },
                    });
                }
            }
            if let Some(image) = docker_image(&command.words) {
                let line = line_of(&run, command.line, &image, &lines);
                let mut local = Vec::new();
                judge_image(
                    &image,
                    line,
                    path,
                    image_rules,
                    &mut local,
                    unclassified,
                    "",
                )?;
                for finding in local {
                    found.insert(finding.id.clone(), finding);
                }
            }
        }
    }
    findings.extend(found.into_values());
    Ok(())
}

#[allow(dead_code)]
fn _error(error: JsError) -> JsError {
    error
}

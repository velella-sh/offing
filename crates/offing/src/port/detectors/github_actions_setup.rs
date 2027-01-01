//! Port of `src/detectors/github-actions-setup.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::port::detectors::github_actions_matrix::matrix_note;
use crate::port::detectors::github_actions_node::{
    NodeVersionClass, SetupInput, SetupNodeVersion, classify_node_version, setup_versions,
};
use crate::port::detectors::java::jdk_version::{jdk_rule_version, parse_jdk_version};
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, js_trim};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{DetectorFinding, DetectorUnclassifiedReference, SourceLocation};

#[derive(Clone)]
pub struct RuntimeSource {
    pub component: String,
    pub key: String,
    pub runtime: String,
    pub registry: String,
    pub purl: String,
    pub plain: Option<fn(&str) -> String>,
}

impl RuntimeSource {
    pub fn setup_input(&self) -> SetupInput {
        SetupInput {
            component: self.component.clone(),
            key: self.key.clone(),
        }
    }
}

fn setup_action(
    component: &str,
    key: &str,
    runtime: &str,
    registry: &str,
    purl: &str,
    plain: Option<fn(&str) -> String>,
) -> RuntimeSource {
    RuntimeSource {
        component: component.to_owned(),
        key: key.to_owned(),
        runtime: runtime.to_owned(),
        registry: registry.to_owned(),
        purl: purl.to_owned(),
        plain,
    }
}

static JAVA_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:\.x|[-+].*)$").unwrap());
static RUBY_PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ruby-").unwrap());
static RUBY_PATCH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"p\d+$").unwrap());
static OTP_PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^OTP-").unwrap());
static OTP_FOURTH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+\.\d+\.\d+)(?:\.\d+)+$").unwrap());

fn java_plain(value: &str) -> String {
    let trimmed = JAVA_SUFFIX.replace(value, "").into_owned();
    let major = parse_jdk_version(&trimmed)
        .ok()
        .flatten()
        .and_then(|parsed| parsed.get("major").and_then(Value::as_f64));
    match major {
        Some(major) => jdk_rule_version(major).unwrap_or_else(|_| value.to_owned()),
        None => value.to_owned(),
    }
}

fn ruby_plain(value: &str) -> String {
    let text = RUBY_PREFIX.replace(value, "").into_owned();
    RUBY_PATCH.replace(&text, "").into_owned()
}

fn otp_plain(value: &str) -> String {
    let text = OTP_PREFIX.replace(value, "").into_owned();
    OTP_FOURTH.replace(&text, "$1").into_owned()
}

pub fn setup_actions() -> Vec<RuntimeSource> {
    vec![
        setup_action(
            "actions/setup-go",
            "go-version",
            "Go",
            "registry/go.json",
            "pkg:generic/golang",
            None,
        ),
        setup_action(
            "actions/setup-java",
            "java-version",
            "JDK",
            "registry/java.json",
            "pkg:generic/java",
            Some(java_plain),
        ),
        setup_action(
            "ruby/setup-ruby",
            "ruby-version",
            "Ruby",
            "registry/ruby.json",
            "pkg:generic/ruby",
            Some(ruby_plain),
        ),
        setup_action(
            "shivammathur/setup-php",
            "php-version",
            "PHP",
            "registry/php.json",
            "pkg:generic/php",
            None,
        ),
        setup_action(
            "erlef/setup-beam",
            "elixir-version",
            "Elixir",
            "registry/elixir.json",
            "pkg:generic/elixir",
            None,
        ),
        setup_action(
            "erlef/setup-beam",
            "otp-version",
            "Erlang/OTP",
            "registry/elixir.json",
            "pkg:generic/erlang",
            Some(otp_plain),
        ),
        setup_action(
            "oven-sh/setup-bun",
            "bun-version",
            "Bun",
            "registry/deno.json",
            "pkg:generic/bun",
            None,
        ),
        setup_action(
            "denoland/setup-deno",
            "deno-version",
            "Deno",
            "registry/deno.json",
            "pkg:generic/deno",
            None,
        ),
    ]
}

fn not_a_version(value: &str) -> bool {
    matches!(value, "default" | ".ruby-version" | ".tool-versions")
}

fn versions(contents: &str, setup: &RuntimeSource) -> Vec<SetupNodeVersion> {
    let input = setup.setup_input();
    setup_versions(contents, &input)
        .into_iter()
        .flat_map(|entry| {
            if !entry.value.contains('\n') {
                return vec![entry];
            }
            entry
                .value
                .split('\n')
                .enumerate()
                .filter_map(|(index, value)| {
                    let text = js_trim(value);
                    if text.is_empty() {
                        return None;
                    }
                    Some(SetupNodeVersion {
                        value: text.to_owned(),
                        line: entry.line + index + 1,
                        expression: text.contains("${{"),
                        combinations: entry.combinations.clone(),
                    })
                })
                .collect()
        })
        .collect()
}

pub struct JudgeOutcome {
    pub finding: Option<DetectorFinding>,
    pub reason: Option<String>,
}

pub fn judge_runtime_version(
    setup: &RuntimeSource,
    entry: &SetupNodeVersion,
    path: &str,
    rules: &[Value],
) -> CoreResult<JudgeOutcome> {
    if entry.expression {
        return Ok(JudgeOutcome {
            finding: None,
            reason: Some("the version is an expression, which Offing does not evaluate".to_owned()),
        });
    }
    let written = match setup.plain {
        Some(plain) => plain(&entry.value),
        None => entry.value.clone(),
    };
    let version = classify_node_version(&written);
    let (lowest, highest) = match version {
        NodeVersionClass::Unclassified { .. } => {
            return Ok(JudgeOutcome {
                finding: None,
                reason: Some(format!(
                    "\"{}\" is not a plain version, so Offing does not read it",
                    entry.value
                )),
            });
        }
        NodeVersionClass::Versions { lowest, highest } => (lowest, highest),
    };
    let covers = |rule: &Value, value: &str| rule_covers(rule, value).unwrap_or(false);
    if let Some(rule) = rules
        .iter()
        .find(|rule| covers(rule, &lowest) && covers(rule, &highest))
    {
        let summary = format!(
            "{path} installs {} {} with {}{}. {}",
            setup.runtime,
            entry.value,
            setup.component,
            matrix_note(entry.combinations.as_deref()),
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        );
        return Ok(JudgeOutcome {
            finding: Some(rule_finding(rule, path, entry.line as f64, &summary)?),
            reason: None,
        });
    }
    if rules
        .iter()
        .any(|rule| covers(rule, &lowest) || covers(rule, &highest))
    {
        return Ok(JudgeOutcome {
            finding: None,
            reason: Some(format!(
                "\"{}\" is a floating release line that spans supported and unsupported versions",
                entry.value
            )),
        });
    }
    Ok(JudgeOutcome {
        finding: None,
        reason: None,
    })
}

/// Judges the version inputs of the setup actions with the same runtime rules as the ecosystem detectors.
pub fn judge_setup_actions(
    contents: &str,
    path: &str,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    let mut seen = HashSet::new();
    let lower_contents = contents.to_lowercase();
    for setup in setup_actions() {
        if !lower_contents.contains(&setup.component.to_lowercase()) {
            continue;
        }
        let entries: Vec<SetupNodeVersion> = versions(contents, &setup)
            .into_iter()
            .filter(|entry| !not_a_version(&entry.value))
            .collect();
        if entries.is_empty() {
            continue;
        }
        let document = load_data_file(&setup.registry)?;
        let rules: Vec<Value> = document
            .get("rules")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|rule| {
                rule.get("purl").and_then(Value::as_str) == Some(setup.purl.as_str())
                    && rule.get("usage").is_none_or(|value| value.is_null())
            })
            .collect();
        for entry in entries {
            let outcome = judge_runtime_version(&setup, &entry, path, &rules)?;
            if let Some(finding) = outcome.finding
                && seen.insert(finding.id.clone())
            {
                findings.push(finding);
            }
            if let Some(reason) = outcome.reason {
                unclassified.push(DetectorUnclassifiedReference {
                    component: setup.component.clone(),
                    reference: format!("{}: {}", setup.key, entry.value),
                    reason: format!("{reason}{}", matrix_note(entry.combinations.as_deref())),
                    location: SourceLocation {
                        path: path.to_owned(),
                        line: Some(entry.line as f64),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
        }
    }
    Ok(())
}

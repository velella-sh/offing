//! Port of `src/fix-hint.ts`.

use std::sync::LazyLock;

use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::port::ebb_data::bundled_rules;
use crate::port::offing_error::{PortError, PortResult};
use crate::port::required::{JsError, js_string};
use crate::port::runtime_lines::runtime_schedule;

/// What a guard answer adds so an agent can apply the reviewed replacement without a human.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixHint {
    /// A release line of the runtime or action to write instead, from Ebb's data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_version: Option<String>,
    /// A shell command that swaps an npm or PyPI package for its reviewed replacement. Offing never runs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_command: Option<String>,
}

const MAX_COMMAND_LENGTH: usize = 500;

fn package_name_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\A(?:@[a-z0-9~][a-z0-9._~-]*/)?[a-z0-9~][a-z0-9._~-]*\z").unwrap()
    });
    &PATTERN
}

fn purl_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\Apkg:(npm|pypi)/([^?#]+)").unwrap());
    &PATTERN
}

fn action_version_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@(v\d+(?:\.\d+)*)").unwrap());
    &PATTERN
}

// shortcut: always npm or pip; pick pnpm, yarn or uv once a check can see the repository's lockfile.
fn manager(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "npm" => Some(("npm uninstall", "npm install")),
        "pypi" => Some(("pip uninstall -y", "pip install")),
        _ => None,
    }
}

fn not_a_package(name: &str) -> bool {
    matches!(name, "fetch" | "latest")
}

// shortcut: Node 22 builtin names. Add new builtins here if the supported Node line grows.
const NODE_BUILTINS: [&str; 54] = [
    "assert",
    "assert/strict",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "dns/promises",
    "domain",
    "events",
    "fs",
    "fs/promises",
    "http",
    "http2",
    "https",
    "inspector",
    "inspector/promises",
    "module",
    "net",
    "os",
    "path",
    "path/posix",
    "path/win32",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "readline/promises",
    "repl",
    "stream",
    "stream/consumers",
    "stream/promises",
    "stream/web",
    "string_decoder",
    "sys",
    "timers",
    "timers/promises",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "util/types",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
];

fn is_builtin(name: &str) -> bool {
    if let Some(rest) = name.strip_prefix("node:") {
        return NODE_BUILTINS.contains(&rest)
            || matches!(rest, "sea" | "test" | "test/reporters" | "sqlite");
    }
    NODE_BUILTINS.contains(&name)
}

fn strip_version_from_name(name: &str) -> String {
    let decoded = if name
        .as_bytes()
        .get(..3)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"%40"))
    {
        format!("@{}", &name[3..])
    } else {
        name.to_owned()
    };
    let start = decoded.chars().next().map_or(0, char::len_utf8);
    match decoded[start..].find('@') {
        Some(offset) => decoded[..start + offset].to_owned(),
        None => decoded,
    }
}

pub fn package_fix_command(purl: &str, replacement: Option<&str>) -> Option<String> {
    let captures = purl_regex().captures(purl)?;
    let kind = captures.get(1)?.as_str();
    let manager = manager(kind)?;
    let replacement = replacement.filter(|value| !value.is_empty())?;
    let name = strip_version_from_name(captures.get(2)?.as_str());
    if !package_name_regex().is_match(&name) || !package_name_regex().is_match(replacement) {
        return None;
    }
    if name == replacement || not_a_package(replacement) || is_builtin(replacement) {
        return None;
    }
    let command = format!("{} {} && {} {}", manager.0, name, manager.1, replacement);
    if command.len() > MAX_COMMAND_LENGTH {
        return None;
    }
    Some(command)
}

fn from_js(error: JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

pub fn rule_purl(rule_id: &str) -> PortResult<Option<String>> {
    if !(rule_id.starts_with("npm.package.") || rule_id.starts_with("python.package.")) {
        return Ok(None);
    }
    let rules = bundled_rules().map_err(from_js)?;
    Ok(rules
        .iter()
        .find(|rule| rule.get("id").and_then(Value::as_str) == Some(rule_id))
        .and_then(|rule| rule.get("purl").and_then(Value::as_str))
        .map(str::to_owned))
}

fn runtime_for_rule(rule_id: &str) -> Option<&'static str> {
    if rule_id.starts_with("nodejs.runtime.") || rule_id.starts_with("container.node.") {
        return Some("node");
    }
    if rule_id.starts_with("python.runtime.") || rule_id.starts_with("container.python.") {
        return Some("python");
    }
    None
}

fn today_utc() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

pub fn suggested_version_on(
    rule_id: &str,
    replacement: Option<&str>,
    runtimes: bool,
    date: Option<&str>,
) -> PortResult<Option<String>> {
    if rule_id.starts_with("github-actions.") {
        let text = replacement.unwrap_or("");
        return Ok(action_version_regex()
            .captures(text)
            .and_then(|captures| captures.get(1))
            .map(|group| group.as_str().to_owned()));
    }
    let Some(runtime) = runtime_for_rule(rule_id) else {
        return Ok(None);
    };
    if !runtimes {
        return Ok(None);
    }
    let day = match date {
        Some(day) => day.to_owned(),
        None => today_utc(),
    };
    let schedule = runtime_schedule(&json!(runtime), &day).map_err(from_js)?;
    Ok(schedule
        .get("recommended")
        .and_then(Value::as_str)
        .map(str::to_owned))
}

pub fn suggested_version(
    rule_id: &str,
    replacement: Option<&str>,
    runtimes: bool,
) -> PortResult<Option<String>> {
    suggested_version_on(rule_id, replacement, runtimes, None)
}

fn rule_id_and_replacement(finding: &Value) -> (&str, Option<&str>) {
    (
        finding.get("ruleId").and_then(Value::as_str).unwrap_or(""),
        finding.get("replacement").and_then(Value::as_str),
    )
}

pub fn fix_hint_for(
    rule_id: &str,
    replacement: Option<&str>,
    purl: Option<&str>,
    runtimes: bool,
    date: Option<&str>,
) -> PortResult<FixHint> {
    let target = match purl {
        Some(purl) => Some(purl.to_owned()),
        None => rule_purl(rule_id)?,
    };
    let fix_command = target
        .as_deref()
        .and_then(|target| package_fix_command(target, replacement));
    let suggested_version = suggested_version_on(rule_id, replacement, runtimes, date)?;
    Ok(FixHint {
        suggested_version,
        fix_command,
    })
}

pub fn fix_hint_on(
    finding: &Value,
    purl: Option<&str>,
    runtimes: bool,
    date: Option<&str>,
) -> PortResult<FixHint> {
    let (rule_id, replacement) = rule_id_and_replacement(finding);
    fix_hint_for(rule_id, replacement, purl, runtimes, date)
}

/// The hint for one finding; `purl` is the checked package when the caller already knows it.
pub fn fix_hint(finding: &Value, purl: Option<&str>, runtimes: bool) -> PortResult<FixHint> {
    fix_hint_on(finding, purl, runtimes, None)
}

fn with_fix_hints_at(
    findings: &[Value],
    runtimes: bool,
    date: Option<&str>,
) -> PortResult<Vec<Value>> {
    let day = match date {
        Some(day) => day.to_owned(),
        None => today_utc(),
    };
    let mut result = Vec::with_capacity(findings.len());
    for finding in findings {
        let hint = fix_hint_on(finding, None, runtimes, Some(&day))?;
        let mut value = finding.clone();
        if let Some(object) = value.as_object_mut() {
            if let Some(version) = hint.suggested_version {
                object.insert("suggestedVersion".into(), Value::String(version));
            }
            if let Some(command) = hint.fix_command {
                object.insert("fixCommand".into(), Value::String(command));
            }
        }
        result.push(value);
    }
    Ok(result)
}

/// `runtimes: false` leaves runtime versions out: reading a release schedule breaks the edit hook's 250 ms budget.
pub fn with_fix_hints(findings: &[Value], runtimes: bool) -> PortResult<Vec<Value>> {
    with_fix_hints_at(findings, runtimes, None)
}

pub fn with_fix_hints_on(findings: &[Value], runtimes: bool, date: &str) -> PortResult<Vec<Value>> {
    with_fix_hints_at(findings, runtimes, Some(date))
}

/// The hook feedback lines for a hint, indented under its finding.
pub fn fix_hint_lines(finding: &FixHint) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(version) = &finding.suggested_version {
        lines.push(format!("   Suggested version: {version}"));
    }
    if let Some(command) = &finding.fix_command {
        lines.push(format!("   Run: {command}"));
    }
    lines
}

/// The same lines for a finding/hint object carried as JSON.
pub fn fix_hint_lines_value(finding: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(version) = finding
        .get("suggestedVersion")
        .filter(|value| !value.is_null())
    {
        lines.push(format!(
            "   Suggested version: {}",
            js_string(Some(version))
        ));
    }
    if let Some(command) = finding.get("fixCommand").filter(|value| !value.is_null()) {
        lines.push(format!("   Run: {}", js_string(Some(command))));
    }
    lines
}

/// Convenience constructor for a hint object that preserves the field names the host reads.
pub fn fix_hint_value(hint: &FixHint) -> Value {
    let mut object = Map::new();
    if let Some(version) = &hint.suggested_version {
        object.insert("suggestedVersion".into(), Value::String(version.clone()));
    }
    if let Some(command) = &hint.fix_command {
        object.insert("fixCommand".into(), Value::String(command.clone()));
    }
    Value::Object(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_package_commands_and_rejects_unsafe_names() {
        assert_eq!(
            package_fix_command("pkg:npm/%40hapi/joi@17.0.0", Some("joi")).as_deref(),
            Some("npm uninstall @hapi/joi && npm install joi")
        );
        assert_eq!(
            package_fix_command("pkg:pypi/sklearn", Some("scikit-learn")).as_deref(),
            Some("pip uninstall -y sklearn && pip install scikit-learn")
        );
        for replacement in ["URL", "fetch", "latest", "url", "a or b", "-g", "fs"] {
            assert_eq!(
                package_fix_command("pkg:npm/request", Some(replacement)),
                None
            );
        }
        assert_eq!(package_fix_command("pkg:npm/a%20b", Some("pug")), None);
        assert_eq!(package_fix_command("pkg:cargo/a", Some("b")), None);
    }
}

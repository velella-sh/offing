//! Port of `src/guard.ts`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use velella_ebb::purl::{identity_of, parse_purl};

use crate::port::check_dependency::check_dependency;
use crate::port::cli_args::guard_option_count;
use crate::port::guard_parse::{GuardPackage, GuardRequest, guard_usage_error, parse_install};
use crate::port::offing_error::{PortError, PortResult};

pub use crate::port::guard_parse::parse_npm_package;

pub const SEVERITY_VALUES: [&str; 5] = ["info", "low", "medium", "high", "critical"];

pub fn parse_npm_install(args: &[String]) -> PortResult<GuardRequest> {
    parse_install("npm", args)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GuardCheck {
    pub package: GuardPackage,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub type GuardCheckCallback = Box<dyn Fn(&GuardPackage) -> PortResult<Value>>;
pub type GuardRunCallback = Box<dyn Fn(&GuardRequest) -> PortResult<i32>>;
pub type GuardReportCallback = Box<dyn Fn(&str)>;

#[derive(Default)]
pub struct GuardOptions {
    /// Refuse a package whose highest severity is at or above this value. Defaults to `high`.
    pub fail_on: Option<String>,
    /// Run the install even when a package would be refused.
    pub override_: bool,
    /// Canonical package identities or versioned package URLs permitted for this invocation.
    pub allow: Vec<String>,
    pub verbose: bool,
    /// Lookup used for each package; defaults to the bundled lifecycle rules.
    pub check: Option<GuardCheckCallback>,
    /// Package-manager call used when every package is allowed; defaults to running the command.
    pub run: Option<GuardRunCallback>,
    /// Receives diagnostics before the package manager runs.
    pub report: Option<GuardReportCallback>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardResult {
    pub allowed: bool,
    pub exit_code: i32,
    pub checks: Vec<GuardCheck>,
    pub blockers: Vec<GuardCheck>,
    /// Diagnostics printed before running or refusing the install.
    pub output: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedGuardOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on: Option<String>,
    #[serde(rename = "override")]
    pub override_: bool,
    pub allow: Vec<String>,
    pub verbose: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedGuard {
    pub request: GuardRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on: Option<String>,
    #[serde(rename = "override")]
    pub override_: bool,
    pub allow: Vec<String>,
    pub verbose: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GuardDecision {
    pub allowed: bool,
    pub blockers: Vec<GuardCheck>,
}

fn severity_rank(value: &str) -> Option<usize> {
    SEVERITY_VALUES
        .iter()
        .position(|severity| *severity == value)
}

fn meets_threshold(severity: Option<&str>, gate: &str) -> bool {
    let Some(severity) = severity else {
        return false;
    };
    if gate == "none" {
        return false;
    }
    let Some(severity) = severity_rank(severity) else {
        return false;
    };
    let Some(gate) = severity_rank(gate) else {
        return false;
    };
    severity >= gate
}

/// Whether an affected check is severe enough for the gate.
pub fn blocks_install(check: &Value, fail_on: Option<&str>) -> bool {
    let status = check.get("status").and_then(Value::as_str);
    let severity = check.get("severity").and_then(Value::as_str);
    status == Some("affected") && meets_threshold(severity, fail_on.unwrap_or("high"))
}

fn is_allowed_value(entry: &GuardCheck, allow: &[String]) -> bool {
    let label = package_label(entry);
    allow
        .iter()
        .any(|purl| purl == &entry.package.purl || purl == &label)
}

/// Decides whether the install may run. Pure: it performs no lookup and runs nothing.
pub fn evaluate_guard(checks: &[GuardCheck], options: &GuardOptions) -> GuardDecision {
    let blockers: Vec<GuardCheck> = checks
        .iter()
        .filter(|entry| {
            entry.error.is_some()
                || entry
                    .check
                    .as_ref()
                    .is_some_and(|check| blocks_install(check, options.fail_on.as_deref()))
        })
        .cloned()
        .collect();
    let allowed = options.override_
        || blockers
            .iter()
            .all(|entry| is_allowed_value(entry, &options.allow));
    GuardDecision { allowed, blockers }
}

fn default_check(entry: &GuardPackage) -> PortResult<Value> {
    let mut input = Map::new();
    input.insert("purl".into(), Value::String(entry.purl.clone()));
    if let Some(version) = &entry.version {
        input.insert("version".into(), Value::String(version.clone()));
    }
    check_dependency(&Value::Object(input))
}

/// Looks up every package before anything is installed. A failed lookup blocks rather than guesses.
pub fn check_guard_packages(packages: &[GuardPackage], options: &GuardOptions) -> Vec<GuardCheck> {
    let mut checks = Vec::with_capacity(packages.len());
    for entry in packages {
        let result = match &options.check {
            Some(check) => check(entry),
            None => default_check(entry),
        };
        match result {
            Ok(check) => checks.push(GuardCheck {
                package: entry.clone(),
                check: Some(check),
                error: None,
            }),
            Err(error) => checks.push(GuardCheck {
                package: entry.clone(),
                check: None,
                error: Some(error.message),
            }),
        }
    }
    checks
}

fn run_package_manager(request: &GuardRequest) -> PortResult<i32> {
    let args: Vec<&str> = request
        .arguments
        .iter()
        .map(|argument| argument.value.as_str())
        .collect();
    if cfg!(windows) && args.iter().any(|argument| argument.contains(['\r', '\n'])) {
        return Err(guard_usage_error(
            "Package manager arguments cannot contain line breaks on Windows.",
        ));
    }
    let status = std::process::Command::new(&request.command)
        .args(&args)
        .status()
        .map_err(|error| PortError::plain(error.to_string()))?;
    Ok(status.code().unwrap_or(1))
}

fn request_packages(request: &GuardRequest) -> Vec<GuardPackage> {
    let mut packages = Vec::new();
    for argument in &request.arguments {
        if let Some(requirements) = &argument.requirements {
            packages.extend(requirements.iter().cloned());
        } else if let Some(entry) = &argument.package {
            packages.push(entry.clone());
        }
    }
    packages
}

pub fn package_label(entry: &GuardCheck) -> String {
    match entry
        .package
        .version
        .as_deref()
        .filter(|version| !version.is_empty())
    {
        Some(version) => format!("{}@{}", entry.package.purl, version),
        None => entry.package.purl.clone(),
    }
}

pub fn render_check(entry: &GuardCheck) -> Vec<String> {
    let label = package_label(entry);
    if let Some(error) = &entry.error {
        return vec![format!("{label}: could not check ({error}).")];
    }
    let Some(check) = &entry.check else {
        return Vec::new();
    };
    let findings = check
        .get("findings")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if findings.is_empty() {
        let message = check.get("message").and_then(Value::as_str).unwrap_or("");
        return vec![format!("{label}: {message}")];
    }
    let mut lines = Vec::new();
    for finding in findings {
        let field = |key: &str| finding.get(key).and_then(Value::as_str).unwrap_or("");
        lines.push(format!(
            "{label} — {} ({}, {})",
            field("title"),
            field("severity"),
            field("event")
        ));
        lines.push(field("summary").to_owned());
        if let Some(replacement) = finding.get("replacement").and_then(Value::as_str) {
            lines.push(format!("Replacement: {replacement}"));
        }
        if let Some(deadline) = finding.get("deadline").and_then(Value::as_str) {
            lines.push(format!("Deadline: {deadline}"));
        }
        if let Some(sources) = finding.get("sources").and_then(Value::as_array) {
            for source in sources {
                let url = source.get("url").and_then(Value::as_str).unwrap_or("");
                lines.push(format!("Evidence: {url}"));
            }
        }
    }
    lines
}

pub fn one_line(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut breaking = false;
    for character in value.chars() {
        if character == '\r' || character == '\n' {
            if !breaking {
                out.push(' ');
            }
            breaking = true;
        } else {
            out.push(character);
            breaking = false;
        }
    }
    out
}

pub fn finding_lines(entry: &GuardCheck) -> Vec<String> {
    let finding = entry
        .check
        .as_ref()
        .and_then(|check| check.get("findings"))
        .and_then(Value::as_array)
        .and_then(|findings| findings.first());
    let heading = match finding {
        Some(finding) => format!(
            "{} — {}",
            package_label(entry),
            finding.get("title").and_then(Value::as_str).unwrap_or("")
        ),
        None => render_check(entry).into_iter().next().unwrap_or_default(),
    };
    let replacement = finding
        .and_then(|finding| finding.get("replacement"))
        .and_then(Value::as_str)
        .unwrap_or("none recorded");
    let evidence = finding
        .and_then(|finding| finding.get("sources"))
        .and_then(Value::as_array)
        .and_then(|sources| sources.first())
        .and_then(|source| source.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("unavailable");
    vec![
        one_line(&heading),
        format!("Replacement: {}", one_line(replacement)),
        format!("Evidence: {}", one_line(evidence)),
    ]
}

fn render_refusal_inner(
    request: &GuardRequest,
    blockers: &[GuardCheck],
    fail_on: Option<&str>,
    verbose: bool,
    no_data: &str,
) -> PortResult<String> {
    let first = blockers
        .first()
        .ok_or_else(|| PortError::plain("missing guard blocker"))?;
    if verbose {
        let base = render_refusal_inner(request, blockers, fail_on, false, no_data)?;
        let mut lines = vec![base, String::new()];
        for blocker in blockers {
            lines.extend(render_check(blocker));
        }
        return Ok(lines.join("\n"));
    }
    let suffix = if no_data.is_empty() {
        String::new()
    } else {
        format!(" {no_data}")
    };
    let mut lines = vec![format!(
        "offing guard: refused to run {} ({} blocked, --fail-on {}).",
        request.command,
        blockers.len(),
        fail_on.unwrap_or("high")
    )];
    lines.extend(finding_lines(first));
    lines.push(one_line(&format!(
        "Use --allow <purl> or --force before {} to override, or --verbose for details.{suffix}",
        request.command
    )));
    Ok(lines.join("\n"))
}

pub fn render_refusal(
    request: &GuardRequest,
    blockers: &[GuardCheck],
    options: &GuardOptions,
    no_data: &str,
) -> PortResult<String> {
    render_refusal_inner(
        request,
        blockers,
        options.fail_on.as_deref(),
        options.verbose,
        no_data,
    )
}

pub fn render_allowed(
    request: &GuardRequest,
    blockers: &[GuardCheck],
    options: &GuardOptions,
) -> Vec<String> {
    if blockers.is_empty() {
        return Vec::new();
    }
    if options.override_ {
        let mut lines = vec![format!(
            "offing guard: running {} anyway because --force was given.",
            request.command
        )];
        for blocker in blockers {
            lines.extend(render_check(blocker));
        }
        return lines;
    }
    blockers
        .iter()
        .map(|entry| {
            format!(
                "offing guard: --allow override used for {}",
                package_label(entry)
            )
        })
        .collect()
}

/// Checks the requested packages and runs the manager only when the gate allows it.
pub fn run_guard(request: &GuardRequest, options: GuardOptions) -> PortResult<GuardResult> {
    let checks = check_guard_packages(&request_packages(request), &options);
    let decision = evaluate_guard(&checks, &options);
    let no_data = checks
        .iter()
        .filter(|entry| {
            entry
                .check
                .as_ref()
                .and_then(|check| check.get("status"))
                .and_then(Value::as_str)
                == Some("no-data")
        })
        .map(|entry| format!("no data for {}", package_label(entry)))
        .collect::<Vec<_>>()
        .join(", ");
    let output = if decision.allowed {
        let mut lines = render_allowed(request, &decision.blockers, &options);
        if !no_data.is_empty() {
            lines.push(no_data);
        }
        lines.join("\n")
    } else {
        let blocked: Vec<GuardCheck> = decision
            .blockers
            .iter()
            .filter(|entry| !is_allowed_value(entry, &options.allow))
            .cloned()
            .collect();
        render_refusal(request, &blocked, &options, &no_data)?
    };
    if !output.is_empty()
        && let Some(report) = &options.report
    {
        report(&output);
    }
    if !decision.allowed {
        return Ok(GuardResult {
            allowed: false,
            exit_code: 1,
            checks,
            blockers: decision.blockers,
            output,
        });
    }
    let exit_code = match &options.run {
        Some(run) => run(request)?,
        None => run_package_manager(request)?,
    };
    Ok(GuardResult {
        allowed: true,
        exit_code,
        checks,
        blockers: decision.blockers,
        output,
    })
}

fn parse_gate(value: Option<&str>) -> PortResult<String> {
    match value {
        Some(value) if value == "none" || severity_rank(value).is_some() => Ok(value.to_owned()),
        _ => Err(guard_usage_error(format!(
            "--fail-on needs one of: none, {}.",
            SEVERITY_VALUES.join(", ")
        ))),
    }
}

pub fn parse_allow(value: Option<&str>) -> PortResult<String> {
    let text = value.unwrap_or("");
    let usage = || guard_usage_error("--allow needs a package URL, for example pkg:npm/request.");
    let purl = parse_purl(text).map_err(|_| usage())?;
    if purl.qualifiers.is_some() || purl.subpath.is_some() {
        return Err(usage());
    }
    let identity = identity_of(&purl).map_err(|_| usage())?;
    match purl.version.as_deref() {
        Some(version) => Ok(format!("{identity}@{version}")),
        None => Ok(identity),
    }
}

pub fn parse_guard_options(args: &[String]) -> PortResult<ParsedGuardOptions> {
    let mut options = ParsedGuardOptions {
        fail_on: None,
        override_: false,
        allow: Vec::new(),
        verbose: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        let value = args.get(index + 1).map(String::as_str);
        match argument {
            "--fail-on" => {
                options.fail_on = Some(parse_gate(value)?);
                index += 2;
            }
            "--allow" => {
                options.allow.push(parse_allow(value)?);
                index += 2;
            }
            "--data-version" => {
                if value.is_none_or(|value| value.is_empty() || value.starts_with('-')) {
                    return Err(guard_usage_error(
                        "--data-version needs a version, for example 2026.10.01, or \"bundled\".",
                    ));
                }
                index += 2;
            }
            "--force" => {
                options.override_ = true;
                index += 1;
            }
            "--verbose" => {
                options.verbose = true;
                index += 1;
            }
            other => {
                return Err(guard_usage_error(format!("Unknown guard option: {other}.")));
            }
        }
    }
    Ok(options)
}

/// Offing consumes options before the manager token. All later arguments belong to the manager.
pub fn parse_guard_args(args: &[String]) -> PortResult<ParsedGuard> {
    let index = guard_option_count(args);
    let options = parse_guard_options(&args[..index.min(args.len())])?;
    let manager = args.get(index).ok_or_else(|| {
        guard_usage_error("Missing package manager. Use offing guard npm install <package>.")
    })?;
    let request = parse_install(manager, &args[index + 1..])?;
    Ok(ParsedGuard {
        request,
        fail_on: options.fail_on,
        override_: options.override_,
        allow: options.allow,
        verbose: options.verbose,
    })
}

/// The CLI entry point: parse, check, and run the package manager only when allowed.
pub fn guard_command(args: &[String], options: GuardOptions) -> PortResult<GuardResult> {
    let parsed = parse_guard_args(args)?;
    let mut merged = options;
    if parsed.fail_on.is_some() {
        merged.fail_on = parsed.fail_on;
    }
    merged.override_ = parsed.override_ || merged.override_;
    merged.allow.extend(parsed.allow);
    merged.verbose = parsed.verbose || merged.verbose;
    run_guard(&parsed.request, merged)
}

/// JSON wrapper for callers that hold `GuardCheck` objects as JSON.
pub fn evaluate_guard_value(checks: &[Value], options: Option<&Value>) -> PortResult<Value> {
    let typed: Vec<GuardCheck> = checks
        .iter()
        .map(|check| {
            serde_json::from_value(check.clone())
                .map_err(|error| PortError::plain(format!("Invalid guard check: {error}")))
        })
        .collect::<PortResult<_>>()?;
    let options_value = options.cloned().unwrap_or_else(|| json!({}));
    let object = options_value.as_object().cloned().unwrap_or_default();
    let guard_options = GuardOptions {
        fail_on: object
            .get("failOn")
            .and_then(Value::as_str)
            .map(str::to_owned),
        override_: object
            .get("override")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        verbose: object
            .get("verbose")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        allow: object
            .get("allow")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        ..GuardOptions::default()
    };
    let decision = evaluate_guard(&typed, &guard_options);
    serde_json::to_value(decision).map_err(|error| PortError::plain(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option_args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn parses_allow_identities_and_versioned_purls() {
        assert_eq!(
            parse_allow(Some("pkg:npm/request")).unwrap(),
            "pkg:npm/request"
        );
        assert_eq!(
            parse_allow(Some("pkg:npm/request@2.88.2")).unwrap(),
            "pkg:npm/request@2.88.2"
        );
        assert!(parse_allow(Some("pkg:npm/request?x=y")).is_err());
        assert!(parse_allow(Some("request")).is_err());
    }

    #[test]
    fn parses_guard_options_before_the_manager() {
        let parsed = parse_guard_args(&option_args(&[
            "--data-version",
            "2026.10.01",
            "--fail-on",
            "high",
            "--verbose",
            "npm",
            "install",
            "express",
        ]))
        .unwrap();
        assert_eq!(parsed.fail_on.as_deref(), Some("high"));
        assert!(parsed.verbose);
        assert_eq!(parsed.request.arguments[0].value, "install");
        assert_eq!(parsed.request.arguments[1].value, "express");
    }
}

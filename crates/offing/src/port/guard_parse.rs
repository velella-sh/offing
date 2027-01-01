//! Port of `src/guard-parse.ts`.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Component as PathComponent, Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::offing_error::{PortError, PortResult};
use crate::port::required::js_trim;

/// One package argument, resolved to the identity and version Offing can judge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardPackage {
    /// Canonical package URL without a version.
    pub purl: String,
    /// The version, or the lower bound of a range, named by the install argument.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The argument exactly as written; the package manager receives this.
    pub spec: String,
}

/// One raw package-manager argument, marked when it is a registry package to check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardArgument {
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<GuardPackage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<Vec<GuardPackage>>,
}

/// One package-manager invocation, with its arguments kept in the order the user wrote them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardRequest {
    pub command: String,
    pub arguments: Vec<GuardArgument>,
}

impl GuardArgument {
    fn plain(value: &str) -> Self {
        Self {
            value: value.to_owned(),
            package: None,
            requirements: None,
        }
    }
}

pub fn guard_usage_error(message: impl Into<String>) -> PortError {
    PortError::named("GuardUsageError", "invalid-argument", message)
}

fn npm_name_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A(?:@[A-Za-z0-9._~-]+/)?[A-Za-z0-9._~-]+\z").unwrap());
    &PATTERN
}

fn npm_version_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9._~^<>=*|+ -]+\z").unwrap());
    &PATTERN
}

fn scheme_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A[A-Za-z][A-Za-z0-9+.-]*:").unwrap());
    &PATTERN
}

fn requirement_operand_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A(?:--requirements?(?:[=\s]+|$)|-r[=\s]*)(.*)$").unwrap());
    &PATTERN
}

fn python_constraint_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A(?:===?|~=|!=|<=?|>=?).+").unwrap());
    &PATTERN
}

fn python_exact_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A===?\s*([A-Za-z0-9!+._-]+)\z").unwrap());
    &PATTERN
}

fn requirement_match_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A([A-Za-z0-9][A-Za-z0-9._-]*)(?:\[[^\]]+\])?").unwrap());
    &PATTERN
}

fn remote_requirements_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\A[a-z][a-z\d+.-]*://").unwrap());
    &PATTERN
}

fn comment_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|\s+)#.*$").unwrap());
    &PATTERN
}

fn hash_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+--hash[=\s].*$").unwrap());
    &PATTERN
}

fn continuation_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\\r?\n").unwrap());
    &PATTERN
}

fn is_registry_spec(spec: &str) -> bool {
    if spec.is_empty() || spec.starts_with('.') || spec.starts_with('/') || spec.starts_with('~') {
        return false;
    }
    !scheme_regex().is_match(spec)
}

struct NpmSpec {
    name: String,
    version: Option<String>,
}

fn split_scoped_spec(spec: &str) -> Option<NpmSpec> {
    let slash = spec.find('/')?;
    if slash <= 1 {
        return None;
    }
    match spec[slash + 1..].find('@') {
        None => Some(NpmSpec {
            name: spec.to_owned(),
            version: None,
        }),
        Some(offset) => {
            let at = slash + 1 + offset;
            Some(NpmSpec {
                name: spec[..at].to_owned(),
                version: Some(spec[at + 1..].to_owned()),
            })
        }
    }
}

fn split_unscoped_spec(spec: &str) -> NpmSpec {
    match spec.find('@') {
        None => NpmSpec {
            name: spec.to_owned(),
            version: None,
        },
        Some(at) => NpmSpec {
            name: spec[..at].to_owned(),
            version: Some(spec[at + 1..].to_owned()),
        },
    }
}

fn is_npm_version(version: Option<&str>) -> bool {
    let Some(version) = version else {
        return true;
    };
    if version.is_empty() || version.contains('/') || version.starts_with("npm:") {
        return false;
    }
    npm_version_regex().is_match(version)
}

fn split_npm_spec(spec: &str) -> Option<NpmSpec> {
    if !is_registry_spec(spec) {
        return None;
    }
    let parsed = if spec.starts_with('@') {
        split_scoped_spec(spec)?
    } else {
        split_unscoped_spec(spec)
    };
    if !npm_name_regex().is_match(&parsed.name) || !is_npm_version(parsed.version.as_deref()) {
        return None;
    }
    Some(parsed)
}

/// Resolves one npm install argument, or None when it is not a registry package spec.
pub fn parse_npm_package(spec: &str) -> Option<GuardPackage> {
    let parsed = split_npm_spec(spec)?;
    let version = checkable_version(parsed.version.as_deref());
    let encoded_name = match parsed.name.strip_prefix('@') {
        Some(rest) => format!("%40{rest}"),
        None => parsed.name,
    };
    Some(GuardPackage {
        purl: format!("pkg:npm/{encoded_name}"),
        version,
        spec: spec.to_owned(),
    })
}

const NPM_INSTALL_COMMANDS: [&str; 3] = ["install", "i", "add"];

const NPM_VALUE_FLAGS: [&str; 37] = [
    "-w",
    "--workspace",
    "--prefix",
    "--tag",
    "--cache",
    "--loglevel",
    "--registry",
    "--userconfig",
    "--globalconfig",
    "--location",
    "--save-prefix",
    "--omit",
    "--include",
    "--install-strategy",
    "--also",
    "--os",
    "--cpu",
    "--libc",
    "--scope",
    "--before",
    "--auth-type",
    "--ca",
    "--cafile",
    "--cert",
    "--key",
    "--fetch-retries",
    "--fetch-retry-factor",
    "--fetch-retry-mintimeout",
    "--fetch-retry-maxtimeout",
    "--fetch-timeout",
    "--maxsockets",
    "--proxy",
    "--https-proxy",
    "--noproxy",
    "--script-shell",
    "--node-options",
    "--user-agent",
];

const REGISTRY_ONLY_FLAGS: [&str; 18] = [
    "--config",
    "--cwd",
    "--dir",
    "--filter",
    "--filter-prod",
    "--network-concurrency",
    "--network-timeout",
    "--reporter",
    "--otp",
    "--store-dir",
    "--allow-build",
    "--global-dir",
    "--global-bin-dir",
    "--modules-dir",
    "--virtual-store-dir",
    "--lockfile-dir",
    "-F",
    "-C",
];

const PYTHON_FLAGS: [&str; 54] = [
    "-c",
    "--constraint",
    "-e",
    "--editable",
    "-f",
    "--find-links",
    "-i",
    "--index-url",
    "--extra-index-url",
    "--index",
    "--default-index",
    "--index-strategy",
    "-p",
    "--python",
    "-t",
    "--target",
    "--prefix",
    "--root",
    "--platform",
    "--python-version",
    "--implementation",
    "--abi",
    "--upgrade-strategy",
    "--only-binary",
    "--no-binary",
    "--config-settings",
    "-C",
    "--report",
    "--log",
    "--proxy",
    "--retries",
    "--timeout",
    "--trusted-host",
    "--cert",
    "--client-cert",
    "--cache-dir",
    "--keyring-provider",
    "--progress-bar",
    "--root-user-action",
    "--group",
    "--optional",
    "--package",
    "--project",
    "--directory",
    "--config-file",
    "--color",
    "--override",
    "--build-constraints",
    "--exclude-newer",
    "--prerelease",
    "--resolution",
    "--python-platform",
    "--upgrade-package",
    "--reinstall-package",
];

fn manager_flag_takes_value(command: &str, flag: &str) -> bool {
    if command == "pip" || command == "uv" {
        return PYTHON_FLAGS.contains(&flag);
    }
    if command == "npm" {
        return NPM_VALUE_FLAGS.contains(&flag);
    }
    if REGISTRY_ONLY_FLAGS.contains(&flag) {
        return true;
    }
    if command == "pnpm" && (flag == "-w" || flag == "--workspace") {
        return false;
    }
    NPM_VALUE_FLAGS.contains(&flag)
}

fn normalize_python_name(value: &str) -> String {
    let lower = js_trim(value).to_lowercase();
    let mut out = String::with_capacity(lower.len());
    let mut separator = false;
    for character in lower.chars() {
        if matches!(character, '-' | '_' | '.') {
            if !separator {
                out.push('-');
            }
            separator = true;
        } else {
            out.push(character);
            separator = false;
        }
    }
    out
}

/// Package-local adapter for `parseRequirement` in `src/detectors/python/shared.ts`.
/// The shared detector parser is a deferred stub owned by package-detectors (wave 2); production wiring
/// joins these two packages after their gates pass, and this adapter keeps guard parsing self-contained.
fn parse_requirement(value: &str) -> Option<(String, String)> {
    let clean = js_trim(value);
    if clean.is_empty() || clean.starts_with('#') || clean.starts_with('-') {
        return None;
    }
    let lower = clean.to_ascii_lowercase();
    if lower.starts_with("git+") || lower.starts_with("http:") || lower.starts_with("https:") {
        return None;
    }
    let captures = requirement_match_regex().captures(clean)?;
    let raw_name = captures.get(1)?.as_str();
    let matched = captures.get(0)?.as_str().len();
    let rest_raw = &clean[matched..];
    let rest = rest_raw.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if rest
        .chars()
        .any(|c| matches!(c, '\r' | '\n' | '\u{2028}' | '\u{2029}'))
    {
        return None;
    }
    let constraint = rest
        .split(';')
        .next()
        .map(js_trim)
        .unwrap_or_default()
        .to_owned();
    Some((normalize_python_name(raw_name), constraint))
}

pub fn parse_python_package_with(
    spec: &str,
    parse_requirement: &dyn Fn(&str) -> Option<(String, String)>,
) -> Option<GuardPackage> {
    let (name, constraint) = parse_requirement(spec)?;
    if !constraint.is_empty() && !python_constraint_regex().is_match(&constraint) {
        return None;
    }
    let version = python_exact_regex()
        .captures(&constraint)
        .and_then(|captures| captures.get(1))
        .map(|group| group.as_str().to_owned());
    Some(GuardPackage {
        purl: format!("pkg:pypi/{name}"),
        version,
        spec: spec.to_owned(),
    })
}

pub fn parse_python_package(spec: &str) -> Option<GuardPackage> {
    parse_python_package_with(spec, &parse_requirement)
}

fn requirement_operand(argument: &str) -> Option<String> {
    requirement_operand_regex()
        .captures(argument)
        .map(|captures| {
            captures
                .get(1)
                .map_or("", |group| group.as_str())
                .to_owned()
        })
}

fn strip_quotes(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && (bytes[0] == b'\'' || bytes[0] == b'"')
        && bytes[bytes.len() - 1] == bytes[0]
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            PathComponent::CurDir => {}
            PathComponent::ParentDir => {
                if !out.pop() && !out.has_root() {
                    out.push("..");
                }
            }
            PathComponent::RootDir | PathComponent::Prefix(_) | PathComponent::Normal(_) => {
                out.push(component.as_os_str());
            }
        }
    }
    out
}

fn resolve_path(base: &str, name: &str) -> String {
    let joined = if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        Path::new(base).join(name)
    };
    let absolute = if joined.is_absolute() {
        joined
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(joined)
    };
    normalize_lexical(&absolute).to_string_lossy().into_owned()
}

fn dirname(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        _ if Path::new(path).is_absolute() => "/".to_owned(),
        _ => ".".to_owned(),
    }
}

fn requirement_file(operand: &str, base: &str) -> PortResult<String> {
    let trimmed = strip_quotes(js_trim(operand));
    if trimmed.is_empty()
        || trimmed == "-"
        || remote_requirements_regex().is_match(trimmed)
        || trimmed.contains("${")
    {
        return Err(guard_usage_error("Expected a local requirements file."));
    }
    Ok(resolve_path(base, trimmed))
}

fn read_error(path: &str, detail: impl std::fmt::Display) -> PortError {
    guard_usage_error(format!("Cannot read requirements file {path}: {detail}"))
}

fn io_read_error(path: &str, error: &std::io::Error) -> PortError {
    let detail = match error.kind() {
        std::io::ErrorKind::NotFound => {
            format!("Error: ENOENT: no such file or directory, stat '{path}'")
        }
        std::io::ErrorKind::PermissionDenied => {
            format!("Error: EACCES: permission denied, stat '{path}'")
        }
        _ => format!("Error: {error}"),
    };
    read_error(path, detail)
}

fn requirement_lines(path: &str) -> PortResult<Vec<String>> {
    let metadata = std::fs::metadata(path).map_err(|error| io_read_error(path, &error))?;
    if !metadata.is_file() {
        return Err(read_error(path, "Error: Expected a regular file."));
    }
    let bytes = std::fs::read(path).map_err(|error| io_read_error(path, &error))?;
    let text = String::from_utf8_lossy(&bytes);
    let joined = continuation_regex().replace_all(&text, "");
    Ok(joined
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .map(|line| js_trim(&comment_regex().replace_all(line, "")).to_owned())
        .collect())
}

fn read_requirements_inner(
    path: &str,
    seen: &mut HashSet<String>,
    parse_requirement: &dyn Fn(&str) -> Option<(String, String)>,
) -> PortResult<Vec<GuardPackage>> {
    if !seen.insert(path.to_owned()) {
        return Ok(Vec::new());
    }
    let mut packages = Vec::new();
    for line in requirement_lines(path)? {
        if let Some(include) = requirement_operand(&line) {
            let target = requirement_file(&include, &dirname(path))?;
            packages.extend(read_requirements_inner(&target, seen, parse_requirement)?);
            continue;
        }
        let without_hash = hash_regex().replace(&line, "");
        if let Some(entry) = parse_python_package_with(js_trim(&without_hash), parse_requirement) {
            packages.push(entry);
        }
    }
    Ok(packages)
}

fn read_requirements_with(
    path: &str,
    parse_requirement: &dyn Fn(&str) -> Option<(String, String)>,
) -> PortResult<Vec<GuardPackage>> {
    read_requirements_inner(path, &mut HashSet::new(), parse_requirement)
}

fn flag_args(
    flag: &str,
    following: Option<&str>,
    python: bool,
    takes_value: bool,
    base: &str,
    parse_requirement: &dyn Fn(&str) -> Option<(String, String)>,
) -> PortResult<Vec<GuardArgument>> {
    if python && let Some(operand) = requirement_operand(flag) {
        let target_operand = if operand.is_empty() {
            following.unwrap_or("")
        } else {
            operand.as_str()
        };
        let path = requirement_file(target_operand, base)?;
        let entry = GuardArgument {
            value: flag.to_owned(),
            package: None,
            requirements: Some(read_requirements_with(&path, parse_requirement)?),
        };
        if operand.is_empty() && following.is_some() {
            return Ok(vec![entry, GuardArgument::plain(following.unwrap_or(""))]);
        }
        return Ok(vec![entry]);
    }
    if takes_value && following.is_some() {
        return Ok(vec![
            GuardArgument::plain(flag),
            GuardArgument::plain(following.unwrap_or("")),
        ]);
    }
    Ok(vec![GuardArgument::plain(flag)])
}

/// uv resolves relative requirements paths after applying its global working-directory option.
pub fn uv_directory_with_env(args: &[String], uv_working_dir: Option<&str>) -> String {
    let mut base = uv_working_dir
        .filter(|value| !value.is_empty())
        .unwrap_or(".")
        .to_owned();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--" {
            break;
        }
        if let Some(value) = arg.strip_prefix("--directory=") {
            base = value.to_owned();
        }
        if arg == "--directory"
            && let Some(next) = args.get(index + 1)
        {
            base = next.clone();
        }
        let skips_operand =
            PYTHON_FLAGS.contains(&arg.as_str()) || requirement_operand(arg).as_deref() == Some("");
        if skips_operand {
            index += 1;
        }
        index += 1;
    }
    base
}

pub fn uv_directory(args: &[String]) -> String {
    let env = std::env::var("UV_WORKING_DIR").ok();
    uv_directory_with_env(args, env.as_deref())
}

fn accepts_verb(command: &str, expected: &str, value: &str) -> bool {
    if command == "npm" {
        NPM_INSTALL_COMMANDS.contains(&value)
    } else {
        value == expected
    }
}

fn expected_verb_error(command: &str, expected: &str, value: &str) -> PortError {
    guard_usage_error(format!(
        "Expected `{command} {expected}`; got `{command} {value}`."
    ))
}

pub fn parse_install_with_env(
    command: &str,
    args: &[String],
    uv_working_dir: Option<&str>,
) -> PortResult<GuardRequest> {
    parse_install_with_requirement_parser(command, args, uv_working_dir, &parse_requirement)
}

/// Installation parser with the deferred `src/detectors/python/shared.ts` seam supplied by the caller.
pub fn parse_install_with_requirement_parser(
    command: &str,
    args: &[String],
    uv_working_dir: Option<&str>,
    parse_requirement: &dyn Fn(&str) -> Option<(String, String)>,
) -> PortResult<GuardRequest> {
    let expected = match command {
        "npm" => "install",
        "pnpm" => "add",
        "yarn" => "add",
        "bun" => "add",
        "pip" => "install",
        "uv" => "add",
        _ => {
            return Err(guard_usage_error(format!(
                "Unsupported package manager \"{command}\". Use npm, pnpm, yarn, bun, pip, or uv."
            )));
        }
    };
    let python = command == "pip" || command == "uv";
    let base = if command == "uv" {
        uv_directory_with_env(args, uv_working_dir)
    } else {
        ".".to_owned()
    };
    let mut arguments = Vec::new();
    let mut verb: Option<String> = None;
    let mut positional = false;
    let mut index = 0;

    while index < args.len() {
        let value = &args[index];
        if !positional && value.starts_with('-') {
            if value == "--" {
                positional = true;
            }
            let consumed = flag_args(
                value,
                args.get(index + 1).map(String::as_str),
                python && verb.is_some(),
                manager_flag_takes_value(command, value),
                &base,
                parse_requirement,
            )?;
            index += consumed.len();
            arguments.extend(consumed);
        } else if verb.is_none() {
            if !accepts_verb(command, expected, value) {
                return Err(expected_verb_error(command, expected, value));
            }
            verb = Some(value.clone());
            arguments.push(GuardArgument::plain(value));
            index += 1;
        } else {
            let entry = if python {
                parse_python_package_with(value, parse_requirement)
            } else {
                parse_npm_package(value)
            };
            arguments.push(GuardArgument {
                value: value.clone(),
                package: entry,
                requirements: None,
            });
            index += 1;
        }
    }
    if verb.is_none() {
        return Err(expected_verb_error(command, expected, ""));
    }
    Ok(GuardRequest {
        command: command.to_owned(),
        arguments,
    })
}

pub fn parse_install(command: &str, args: &[String]) -> PortResult<GuardRequest> {
    let env = std::env::var("UV_WORKING_DIR").ok();
    parse_install_with_env(command, args, env.as_deref())
}

/// ```typescript
/// checkableVersion(version: string | undefined): string | undefined
/// ```
pub fn checkable_version(version: Option<&str>) -> Option<String> {
    let version = version?;
    let trimmed = js_trim(version);
    if trimmed.is_empty() {
        return None;
    }
    let sets = parse_semver_range(trimmed)?;
    min_version_for_range(&sets).map(|version| version.text())
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Identifier {
    Number(u64),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Vec<Identifier>,
}

impl SemVer {
    fn text(&self) -> String {
        let mut text = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if !self.prerelease.is_empty() {
            text.push('-');
            let parts: Vec<String> = self
                .prerelease
                .iter()
                .map(|identifier| match identifier {
                    Identifier::Number(number) => number.to_string(),
                    Identifier::Text(part) => part.clone(),
                })
                .collect();
            text.push_str(&parts.join("."));
        }
        text
    }
}

fn is_numeric_text(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn identifier_number(identifier: &Identifier) -> f64 {
    match identifier {
        Identifier::Number(number) => *number as f64,
        Identifier::Text(text) => text.parse::<f64>().unwrap_or(f64::INFINITY),
    }
}

fn compare_identifiers(left: &Identifier, right: &Identifier) -> Ordering {
    let left_numeric = match left {
        Identifier::Number(_) => true,
        Identifier::Text(text) => is_numeric_text(text),
    };
    let right_numeric = match right {
        Identifier::Number(_) => true,
        Identifier::Text(text) => is_numeric_text(text),
    };
    if left_numeric && right_numeric {
        let left = identifier_number(left);
        let right = identifier_number(right);
        return if left == right {
            Ordering::Equal
        } else if left < right {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    if left_numeric {
        return Ordering::Less;
    }
    if right_numeric {
        return Ordering::Greater;
    }
    match (left, right) {
        (Identifier::Text(left), Identifier::Text(right)) => {
            left.encode_utf16().cmp(right.encode_utf16())
        }
        _ => Ordering::Equal,
    }
}

fn compare_semver(left: &SemVer, right: &SemVer) -> Ordering {
    left.major
        .cmp(&right.major)
        .then_with(|| left.minor.cmp(&right.minor))
        .then_with(|| left.patch.cmp(&right.patch))
        .then_with(
            || match (left.prerelease.is_empty(), right.prerelease.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (left_id, right_id) in left.prerelease.iter().zip(&right.prerelease) {
                        let order = compare_identifiers(left_id, right_id);
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    left.prerelease.len().cmp(&right.prerelease.len())
                }
            },
        )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Number(u64),
    Wild,
}

#[derive(Clone, Debug)]
struct PartialVersion {
    major: Option<Part>,
    minor: Option<Part>,
    patch: Option<Part>,
    prerelease: Option<Vec<Identifier>>,
}

fn is_wild(part: Option<Part>) -> bool {
    matches!(part, None | Some(Part::Wild))
}

fn part_number(part: Option<Part>) -> Option<u64> {
    match part {
        Some(Part::Number(number)) => Some(number),
        _ => None,
    }
}

fn parse_prerelease(raw: &str) -> Option<Vec<Identifier>> {
    if raw.is_empty() {
        return None;
    }
    let mut identifiers = Vec::new();
    for part in raw.split('.') {
        if part.is_empty()
            || !part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return None;
        }
        if part.bytes().all(|byte| byte.is_ascii_digit()) {
            if part.len() > 1 && part.starts_with('0') {
                return None;
            }
            let number = part.parse::<u64>().ok();
            if let Some(number) = number.filter(|number| *number < MAX_SAFE_INTEGER) {
                identifiers.push(Identifier::Number(number));
            } else {
                identifiers.push(Identifier::Text(part.to_owned()));
            }
        } else {
            identifiers.push(Identifier::Text(part.to_owned()));
        }
    }
    Some(identifiers)
}

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

fn parse_partial(raw: &str) -> Option<PartialVersion> {
    let trimmed = raw.strip_prefix('v').unwrap_or(raw);
    if trimmed.is_empty() {
        return None;
    }
    let without_build = trimmed.split_once('+').map_or(trimmed, |(left, _)| left);
    let (core, prerelease) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(parse_prerelease(pre)?)),
        None => (without_build, None),
    };
    let components: Vec<&str> = core.split('.').collect();
    if components.is_empty() || components.len() > 3 {
        return None;
    }
    let mut parsed: Vec<Part> = Vec::with_capacity(components.len());
    for component in components {
        if matches!(component, "x" | "X" | "*") {
            parsed.push(Part::Wild);
        } else if !component.is_empty() && component.bytes().all(|byte| byte.is_ascii_digit()) {
            if component.len() > 1 && component.starts_with('0') {
                return None;
            }
            let number = component.parse::<u64>().ok()?;
            if number > MAX_SAFE_INTEGER {
                return None;
            }
            parsed.push(Part::Number(number));
        } else {
            return None;
        }
    }
    let pick = |index: usize| parsed.get(index).copied();
    let major = pick(0);
    let minor = pick(1);
    let patch = pick(2);
    if prerelease.is_some() && parsed.len() != 3 {
        return None;
    }
    Some(PartialVersion {
        major,
        minor,
        patch,
        prerelease,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    Eq,
    Gt,
    Gte,
    Lt,
    Lte,
}

#[derive(Clone, Debug)]
struct Comparator {
    operator: Operator,
    version: Option<SemVer>,
}

impl Comparator {
    fn any() -> Self {
        Self {
            operator: Operator::Eq,
            version: None,
        }
    }

    fn new(operator: Operator, version: SemVer) -> Self {
        Self {
            operator,
            version: Some(version),
        }
    }
}

fn version(major: u64, minor: u64, patch: u64, prerelease: Vec<Identifier>) -> SemVer {
    SemVer {
        major,
        minor,
        patch,
        prerelease,
    }
}

fn prerelease_zero() -> Vec<Identifier> {
    vec![Identifier::Number(0)]
}

fn plus_one(value: u64) -> u64 {
    value + 1
}

fn valid_comparator_version(version: &SemVer) -> bool {
    version.major <= MAX_SAFE_INTEGER
        && version.minor <= MAX_SAFE_INTEGER
        && version.patch <= MAX_SAFE_INTEGER
}

fn valid_comparators(comparators: &[Comparator]) -> bool {
    comparators.iter().all(|comparator| {
        comparator
            .version
            .as_ref()
            .is_none_or(valid_comparator_version)
    })
}

fn expand_full(operator: Operator, partial: &PartialVersion) -> Option<Comparator> {
    let major = part_number(partial.major)?;
    let minor = part_number(partial.minor)?;
    let patch = part_number(partial.patch)?;
    Some(Comparator::new(
        operator,
        version(
            major,
            minor,
            patch,
            partial.prerelease.clone().unwrap_or_default(),
        ),
    ))
}

fn expand_caret(partial: &PartialVersion) -> Option<Vec<Comparator>> {
    if is_wild(partial.major) {
        return Some(vec![Comparator::any()]);
    }
    let major = part_number(partial.major)?;
    if is_wild(partial.minor) {
        return Some(vec![
            Comparator::new(Operator::Gte, version(major, 0, 0, Vec::new())),
            Comparator::new(
                Operator::Lt,
                version(plus_one(major), 0, 0, prerelease_zero()),
            ),
        ]);
    }
    let minor = part_number(partial.minor)?;
    if is_wild(partial.patch) {
        let upper = if major == 0 {
            version(0, plus_one(minor), 0, prerelease_zero())
        } else {
            version(plus_one(major), 0, 0, prerelease_zero())
        };
        return Some(vec![
            Comparator::new(Operator::Gte, version(major, minor, 0, Vec::new())),
            Comparator::new(Operator::Lt, upper),
        ]);
    }
    let patch = part_number(partial.patch)?;
    let lower = version(
        major,
        minor,
        patch,
        partial.prerelease.clone().unwrap_or_default(),
    );
    let upper = if major == 0 {
        if minor == 0 {
            version(0, 0, plus_one(patch), prerelease_zero())
        } else {
            version(0, plus_one(minor), 0, prerelease_zero())
        }
    } else {
        version(plus_one(major), 0, 0, prerelease_zero())
    };
    Some(vec![
        Comparator::new(Operator::Gte, lower),
        Comparator::new(Operator::Lt, upper),
    ])
}

fn expand_tilde(partial: &PartialVersion) -> Option<Vec<Comparator>> {
    if is_wild(partial.major) {
        return Some(vec![Comparator::any()]);
    }
    let major = part_number(partial.major)?;
    if is_wild(partial.minor) {
        return Some(vec![
            Comparator::new(Operator::Gte, version(major, 0, 0, Vec::new())),
            Comparator::new(
                Operator::Lt,
                version(plus_one(major), 0, 0, prerelease_zero()),
            ),
        ]);
    }
    let minor = part_number(partial.minor)?;
    if is_wild(partial.patch) {
        return Some(vec![
            Comparator::new(Operator::Gte, version(major, minor, 0, Vec::new())),
            Comparator::new(
                Operator::Lt,
                version(major, plus_one(minor), 0, prerelease_zero()),
            ),
        ]);
    }
    let patch = part_number(partial.patch)?;
    Some(vec![
        Comparator::new(
            Operator::Gte,
            version(
                major,
                minor,
                patch,
                partial.prerelease.clone().unwrap_or_default(),
            ),
        ),
        Comparator::new(
            Operator::Lt,
            version(major, plus_one(minor), 0, prerelease_zero()),
        ),
    ])
}

fn expand_comparator(operator_text: &str, partial: &PartialVersion) -> Option<Vec<Comparator>> {
    match operator_text {
        "^" => return expand_caret(partial),
        "~" | "~>" => return expand_tilde(partial),
        _ => {}
    }
    // Node's XRANGE keeps invalid wildcard orders unparsed, while caret, tilde and hyphen ranges expand them.
    let invalid_order = (is_wild(partial.major)
        && partial
            .minor
            .is_some_and(|part| !matches!(part, Part::Wild)))
        || (is_wild(partial.minor) && matches!(partial.patch, Some(Part::Number(_))));
    if invalid_order {
        return None;
    }
    let operator = match operator_text {
        "" | "=" => None,
        ">" => Some(Operator::Gt),
        ">=" => Some(Operator::Gte),
        "<" => Some(Operator::Lt),
        "<=" => Some(Operator::Lte),
        _ => return None,
    };
    let x_major = is_wild(partial.major);
    let x_minor = x_major || is_wild(partial.minor);
    let x_patch = x_minor || is_wild(partial.patch);
    if !x_patch {
        return expand_full(operator.unwrap_or(Operator::Eq), partial).map(|c| vec![c]);
    }
    let effective = if operator_text == "=" {
        ""
    } else {
        operator_text
    };
    if x_major {
        if matches!(effective, ">" | "<") {
            return Some(vec![Comparator::new(
                Operator::Lt,
                version(0, 0, 0, prerelease_zero()),
            )]);
        }
        return Some(vec![Comparator::any()]);
    }
    let major = part_number(partial.major)?;
    if !effective.is_empty() {
        let mut major_out = major;
        let mut minor_out = if x_minor {
            0
        } else {
            part_number(partial.minor)?
        };
        let mut op = operator?;
        if matches!(effective, ">") {
            op = Operator::Gte;
            if x_minor {
                major_out = plus_one(major_out);
                minor_out = 0;
            } else {
                minor_out = plus_one(minor_out);
            }
        } else if matches!(effective, "<=") {
            op = Operator::Lt;
            if x_minor {
                major_out = plus_one(major_out);
            } else {
                minor_out = plus_one(minor_out);
            }
        }
        let prerelease = if matches!(effective, "<" | "<=") {
            prerelease_zero()
        } else {
            Vec::new()
        };
        return Some(vec![Comparator::new(
            op,
            version(major_out, minor_out, 0, prerelease),
        )]);
    }
    if x_minor {
        return Some(vec![
            Comparator::new(Operator::Gte, version(major, 0, 0, Vec::new())),
            Comparator::new(
                Operator::Lt,
                version(plus_one(major), 0, 0, prerelease_zero()),
            ),
        ]);
    }
    let minor = part_number(partial.minor)?;
    Some(vec![
        Comparator::new(Operator::Gte, version(major, minor, 0, Vec::new())),
        Comparator::new(
            Operator::Lt,
            version(major, plus_one(minor), 0, prerelease_zero()),
        ),
    ])
}

fn expand_token(token: &str) -> Option<Vec<Comparator>> {
    if token.is_empty() {
        return Some(vec![Comparator::any()]);
    }
    let operators = ["<=", ">=", "~>", "^", "~", ">", "<", "="];
    let (operator_text, mut rest) = operators
        .iter()
        .find_map(|operator| token.strip_prefix(operator).map(|rest| (*operator, rest)))
        .unwrap_or(("", token));
    if matches!(operator_text, "^" | "~" | "~>") {
        rest = rest.trim_start_matches(['v', '=']);
    }
    if rest.is_empty() {
        return None;
    }
    let partial = parse_partial(rest)?;
    expand_comparator(operator_text, &partial)
}

fn hyphen_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\A\s*(.+?)\s+-\s+(.+?)\s*\z").unwrap());
    &PATTERN
}

fn parse_hyphen_partial(raw: &str) -> Option<PartialVersion> {
    let trimmed = js_trim(raw).trim_start_matches(|character: char| {
        character.is_whitespace() || matches!(character, 'v' | '=' | '\u{feff}')
    });
    if trimmed.is_empty() {
        return None;
    }
    parse_partial(trimmed)
}

fn build_regex() -> &'static Regex {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*").unwrap());
    &PATTERN
}

fn collapse_whitespace(value: &str) -> String {
    let trimmed = js_trim(value);
    let mut out = String::with_capacity(trimmed.len());
    let mut space = false;
    for character in trimmed.chars() {
        if character.is_whitespace() {
            if !space {
                out.push(' ');
                space = true;
            }
        } else {
            space = false;
            out.push(character);
        }
    }
    out
}

fn hyphen_comparators(left: &PartialVersion, right: &PartialVersion) -> Option<Vec<Comparator>> {
    let mut comparators = Vec::new();
    if !is_wild(left.major) {
        let major = part_number(left.major)?;
        let lower = if is_wild(left.minor) {
            version(major, 0, 0, Vec::new())
        } else if is_wild(left.patch) {
            version(major, part_number(left.minor)?, 0, Vec::new())
        } else {
            version(
                major,
                part_number(left.minor)?,
                part_number(left.patch)?,
                left.prerelease.clone().unwrap_or_default(),
            )
        };
        comparators.push(Comparator::new(Operator::Gte, lower));
    }
    if !is_wild(right.major) {
        let major = part_number(right.major)?;
        if is_wild(right.minor) {
            comparators.push(Comparator::new(
                Operator::Lt,
                version(plus_one(major), 0, 0, prerelease_zero()),
            ));
        } else if is_wild(right.patch) {
            comparators.push(Comparator::new(
                Operator::Lt,
                version(
                    major,
                    plus_one(part_number(right.minor)?),
                    0,
                    prerelease_zero(),
                ),
            ));
        } else {
            comparators.push(Comparator::new(
                Operator::Lte,
                version(
                    major,
                    part_number(right.minor)?,
                    part_number(right.patch)?,
                    right.prerelease.clone().unwrap_or_default(),
                ),
            ));
        }
    }
    if comparators.is_empty() {
        comparators.push(Comparator::any());
    }
    Some(comparators)
}

fn is_null_comparator(comparator: &Comparator) -> bool {
    comparator.operator == Operator::Lt
        && comparator.version.as_ref().is_some_and(|version| {
            version.major == 0
                && version.minor == 0
                && version.patch == 0
                && version.prerelease == prerelease_zero()
        })
}

fn parse_range_part(range: &str) -> Option<Vec<Comparator>> {
    let stripped = build_regex().replace_all(range, "");
    let trimmed = js_trim(&stripped);
    if trimmed.is_empty() {
        return Some(vec![Comparator::any()]);
    }
    if let Some(captures) = hyphen_regex().captures(trimmed) {
        let left_raw = &captures[1];
        let right_raw = &captures[2];
        let left = parse_hyphen_partial(left_raw);
        let right = parse_hyphen_partial(right_raw);
        if let (Some(left), Some(right)) = (left, right) {
            let full = |partial: &PartialVersion| {
                !is_wild(partial.major) && !is_wild(partial.minor) && !is_wild(partial.patch)
            };
            // Node keeps the raw endpoint in `>=from` / `<=to` unless it rebuilds from groups.
            if (full(&left) && parse_partial(left_raw).is_none())
                || (full(&right)
                    && right.prerelease.is_none()
                    && parse_partial(right_raw).is_none())
            {
                return None;
            }
            return hyphen_comparators(&left, &right).filter(|result| valid_comparators(result));
        }
    }
    let normalized = collapse_whitespace(trimmed);
    // `> 1.2.3` -> `>1.2.3`
    static COMPARATOR_TRIM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?P<op><=?|>=?|=)\s+(?P<ver>[v=]*[0-9xX*]\S*)").unwrap());
    let normalized = COMPARATOR_TRIM
        .replace_all(&normalized, "${op}${ver}")
        .into_owned();
    // `~ 1.2.3` -> `~1.2.3`
    static TILDE_TRIM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?P<ws>\s*)(?:~>?)\s+").unwrap());
    let normalized = TILDE_TRIM.replace_all(&normalized, "${ws}~").into_owned();
    // `^ 1.2.3` -> `^1.2.3`
    static CARET_TRIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?P<ws>\s*)\^\s+").unwrap());
    let normalized = CARET_TRIM.replace_all(&normalized, "${ws}^").into_owned();

    let mut comparators = Vec::new();
    for token in normalized.split_whitespace() {
        comparators.extend(expand_token(token)?);
    }
    if comparators.is_empty() {
        return Some(vec![Comparator::any()]);
    }
    if let Some(null_set) = comparators.iter().find(|c| is_null_comparator(c)) {
        return valid_comparators(&comparators).then(|| vec![(*null_set).clone()]);
    }
    if comparators
        .iter()
        .any(|comparator| comparator.version.is_some())
    {
        comparators.retain(|comparator| comparator.version.is_some());
    }
    valid_comparators(&comparators).then_some(comparators)
}

fn parse_semver_range(range: &str) -> Option<Vec<Vec<Comparator>>> {
    let raw = collapse_whitespace(range);
    let mut sets = Vec::new();
    for part in raw.split("||") {
        sets.push(parse_range_part(js_trim(part))?);
    }
    if sets.is_empty() {
        return None;
    }
    if sets.len() > 1 {
        let first = sets[0].clone();
        sets.retain(|set| !set.first().is_some_and(is_null_comparator));
        if sets.is_empty() {
            sets = vec![first];
        } else if sets.len() > 1
            && let Some(any_set) = sets
                .iter()
                .find(|set| set.len() == 1 && set[0].version.is_none())
                .cloned()
        {
            sets = vec![any_set];
        }
    }
    Some(sets)
}

fn comparator_test(comparator: &Comparator, candidate: &SemVer) -> bool {
    let Some(target) = &comparator.version else {
        return true;
    };
    let order = compare_semver(candidate, target);
    match comparator.operator {
        Operator::Eq => order == Ordering::Equal,
        Operator::Gt => order == Ordering::Greater,
        Operator::Gte => order != Ordering::Less,
        Operator::Lt => order == Ordering::Less,
        Operator::Lte => order != Ordering::Greater,
    }
}

fn set_test(set: &[Comparator], candidate: &SemVer) -> bool {
    if !set
        .iter()
        .all(|comparator| comparator_test(comparator, candidate))
    {
        return false;
    }
    if !candidate.prerelease.is_empty() {
        for comparator in set {
            let Some(target) = &comparator.version else {
                continue;
            };
            if !target.prerelease.is_empty()
                && target.major == candidate.major
                && target.minor == candidate.minor
                && target.patch == candidate.patch
            {
                return true;
            }
        }
        return false;
    }
    true
}

fn range_test(sets: &[Vec<Comparator>], candidate: &SemVer) -> bool {
    sets.iter().any(|set| set_test(set, candidate))
}

fn min_version_set(set: &[Comparator]) -> Option<SemVer> {
    let mut set_min: Option<SemVer> = None;
    for comparator in set {
        let Some(target) = &comparator.version else {
            continue;
        };
        let candidate = match comparator.operator {
            Operator::Gt => {
                let mut candidate = target.clone();
                if candidate.prerelease.is_empty() {
                    candidate.patch = plus_one(candidate.patch);
                } else {
                    candidate.prerelease.push(Identifier::Number(0));
                }
                candidate
            }
            Operator::Eq | Operator::Gte => target.clone(),
            Operator::Lt | Operator::Lte => continue,
        };
        if set_min
            .as_ref()
            .is_none_or(|existing| compare_semver(&candidate, existing) == Ordering::Greater)
        {
            set_min = Some(candidate);
        }
    }
    set_min
}

fn min_version_for_range(sets: &[Vec<Comparator>]) -> Option<SemVer> {
    let zero = version(0, 0, 0, Vec::new());
    if range_test(sets, &zero) {
        return Some(zero);
    }
    let zero_pre = version(0, 0, 0, prerelease_zero());
    if range_test(sets, &zero_pre) {
        return Some(zero_pre);
    }
    let mut minver: Option<SemVer> = None;
    for set in sets {
        if let Some(set_min) = min_version_set(set)
            && minver
                .as_ref()
                .is_none_or(|existing| compare_semver(existing, &set_min) == Ordering::Greater)
        {
            minver = Some(set_min);
        }
    }
    if let Some(candidate) = &minver
        && range_test(sets, candidate)
    {
        return minver;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_lower_bounds_match_common_npm_ranges() {
        assert_eq!(checkable_version(Some("1.2.3")).as_deref(), Some("1.2.3"));
        assert_eq!(checkable_version(Some("^1.2.3")).as_deref(), Some("1.2.3"));
        assert_eq!(
            checkable_version(Some(">=1.0.0 <2.0.0")).as_deref(),
            Some("1.0.0")
        );
        assert_eq!(
            checkable_version(Some("^1.2.3 || ^2.0.0")).as_deref(),
            Some("1.2.3")
        );
        assert_eq!(checkable_version(Some("1.2")).as_deref(), Some("1.2.0"));
        assert_eq!(checkable_version(Some("*")).as_deref(), Some("0.0.0"));
        assert_eq!(checkable_version(Some("latest")), None);
        assert_eq!(checkable_version(Some("1.2.3.4")), None);
    }
}

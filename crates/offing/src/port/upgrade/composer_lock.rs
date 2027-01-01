//! Port of `src/upgrade/composer-lock.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::detectors::package_support::resolve_path;
use crate::port::detectors::php::parse_composer_json::parse_composer_json;
use crate::port::package_files::read_bounded_file;
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

const ANALYZER_ID: &str = "composer-lock";
const LOCKFILE: &str = "composer.lock";
const MANIFEST: &str = "composer.json";

#[derive(Clone, Debug, PartialEq)]
pub struct PhpVersion {
    pub parts: [f64; 4],
    pub suffix: String,
    pub suffix_number: f64,
}

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[vV]?([0-9]+)(?:\.([0-9]+))?(?:\.([0-9]+))?(?:\.([0-9]+))?(?:[-._]?(dev|alpha|beta|rc|pl|patch|a|b|p)([0-9]*))?$")
        .expect("php version")
});
static NUMERIC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[vV]?([0-9]+(?:\.[0-9]+){0,3})").expect("numeric"));
static TERM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(>=|<=|!=|<>|==|=|>|<)?(.+)$").expect("term"));
static HYPHEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([^\s,|]+)\s+-\s+([^\s,|]+)").expect("hyphen"));
static SPACED_OP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(>=|<=|!=|<>|==|=|>|<)\s+").expect("spaced op"));
static SPLIT_TERMS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s,]+").expect("split terms"));
static ALTERNATIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\|\|?\s*").expect("alternative"));
static WILDCARD_TEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(^|\.)[*xX](\.|$)").expect("wildcard"));

fn suffix_rank(suffix: &str) -> f64 {
    match suffix {
        "" => 4.0,
        "dev" => 0.0,
        "alpha" | "a" => 1.0,
        "beta" | "b" => 2.0,
        "rc" => 3.0,
        "pl" | "patch" | "p" => 5.0,
        _ => 4.0,
    }
}

pub fn parse_php_version(text: &str) -> CoreResult<Option<PhpVersion>> {
    let trimmed = js_trim(text);
    let Some(found) = VERSION.captures(trimmed) else {
        return Ok(None);
    };
    let mut parts = [0.0; 4];
    for (index, slot) in parts.iter_mut().enumerate() {
        if let Some(value) = found.get(index + 1) {
            *slot = value.as_str().parse::<f64>().unwrap_or(0.0);
        }
    }
    let suffix = found
        .get(5)
        .map(|value| value.as_str().to_lowercase())
        .unwrap_or_default();
    let suffix_number = match found.get(6) {
        Some(value) if !value.as_str().is_empty() => value.as_str().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    };
    Ok(Some(PhpVersion {
        parts,
        suffix,
        suffix_number,
    }))
}

fn parse_php_version_value(text: &str) -> CoreResult<Option<Value>> {
    Ok(parse_php_version(text)?.map(|version| {
        json!({
            "parts": version.parts.iter().map(|part| json!(part)).collect::<Vec<_>>(),
            "suffix": version.suffix,
            "suffixNumber": version.suffix_number,
        })
    }))
}

pub fn compare_php_versions(left: &PhpVersion, right: &PhpVersion) -> f64 {
    for index in 0..4 {
        let difference = left.parts[index] - right.parts[index];
        if difference != 0.0 {
            return difference;
        }
    }
    let rank = suffix_rank(&left.suffix) - suffix_rank(&right.suffix);
    if rank != 0.0 {
        return rank;
    }
    left.suffix_number - right.suffix_number
}

fn version_from_numbers(parts: &[f64]) -> PhpVersion {
    PhpVersion {
        parts: [
            parts.first().copied().unwrap_or(0.0),
            parts.get(1).copied().unwrap_or(0.0),
            parts.get(2).copied().unwrap_or(0.0),
            parts.get(3).copied().unwrap_or(0.0),
        ],
        suffix: String::new(),
        suffix_number: 0.0,
    }
}

fn numeric_segments(text: &str) -> usize {
    let trimmed = js_trim(text);
    match NUMERIC.captures(trimmed) {
        Some(found) => found
            .get(1)
            .map(|value| value.as_str().split('.').count())
            .unwrap_or(0),
        None => 0,
    }
}

type Predicate = Box<dyn Fn(&PhpVersion) -> bool>;

fn in_range(lower: PhpVersion, upper: PhpVersion) -> Predicate {
    Box::new(move |version| {
        compare_php_versions(version, &lower) >= 0.0 && compare_php_versions(version, &upper) < 0.0
    })
}

fn caret(version_text: &str) -> Option<Predicate> {
    let parsed = parse_php_version(version_text).ok().flatten()?;
    let segments = numeric_segments(version_text);
    if segments == 0 {
        return None;
    }
    let mut upper = parsed.parts;
    let mut index: Option<usize> = None;
    for (position, value) in parsed.parts.iter().enumerate().take(segments.min(3)) {
        if *value != 0.0 {
            index = Some(position);
            break;
        }
    }
    let index = index.unwrap_or(segments.min(3) - 1);
    upper[index] += 1.0;
    for slot in upper.iter_mut().skip(index + 1) {
        *slot = 0.0;
    }
    Some(in_range(parsed, version_from_numbers(&upper)))
}

fn tilde(version_text: &str) -> Option<Predicate> {
    let parsed = parse_php_version(version_text).ok().flatten()?;
    let segments = numeric_segments(version_text);
    if segments == 0 {
        return None;
    }
    let mut upper = parsed.parts;
    let index = segments.saturating_sub(2);
    upper[index] += 1.0;
    for slot in upper.iter_mut().skip(index + 1) {
        *slot = 0.0;
    }
    Some(in_range(parsed, version_from_numbers(&upper)))
}

fn wildcard(version_text: &str) -> Option<Predicate> {
    let parts: Vec<&str> = version_text.split('.').collect();
    let index = parts
        .iter()
        .position(|part| *part == "*" || part.to_lowercase() == "x")?;
    let mut prefix = Vec::new();
    for part in &parts[..index] {
        let parsed: f64 = part.parse().ok()?;
        if parsed.is_nan() || parsed.fract() != 0.0 {
            return None;
        }
        prefix.push(parsed);
    }
    if prefix.is_empty() {
        return Some(Box::new(|_| true));
    }
    let mut upper = prefix.clone();
    if let Some(last) = upper.last_mut() {
        *last += 1.0;
    }
    Some(in_range(
        version_from_numbers(&prefix),
        version_from_numbers(&upper),
    ))
}

fn hyphen_range(lower_text: &str, upper_text: &str) -> Option<Predicate> {
    let lower = parse_php_version(lower_text).ok().flatten()?;
    let upper = parse_php_version(upper_text).ok().flatten()?;
    let segments = numeric_segments(upper_text);
    if segments == 0 {
        return None;
    }
    if segments >= 3 {
        return Some(Box::new(move |version| {
            compare_php_versions(version, &lower) >= 0.0
                && compare_php_versions(version, &upper) <= 0.0
        }));
    }
    let mut upper_parts = upper.parts;
    let index = segments - 1;
    upper_parts[index] += 1.0;
    for slot in upper_parts.iter_mut().skip(index + 1) {
        *slot = 0.0;
    }
    Some(in_range(lower, version_from_numbers(&upper_parts)))
}

fn equal_predicate(target: PhpVersion) -> Predicate {
    Box::new(move |version| compare_php_versions(version, &target) == 0.0)
}

fn predicate_for(operator: &str, target: PhpVersion) -> Predicate {
    match operator {
        ">" => Box::new(move |version| compare_php_versions(version, &target) > 0.0),
        ">=" => Box::new(move |version| compare_php_versions(version, &target) >= 0.0),
        "<" => Box::new(move |version| compare_php_versions(version, &target) < 0.0),
        "<=" => Box::new(move |version| compare_php_versions(version, &target) <= 0.0),
        "!=" | "<>" => Box::new(move |version| compare_php_versions(version, &target) != 0.0),
        _ => equal_predicate(target),
    }
}

fn parse_term(term: &str) -> Option<Predicate> {
    if term.starts_with('\u{0}') {
        let parts: Vec<&str> = term.split('\u{0}').collect();
        let lower = *parts.get(1)?;
        let upper = *parts.get(2)?;
        return hyphen_range(lower, upper);
    }
    let found = TERM.captures(term)?;
    let operator = found.get(1).map(|value| value.as_str()).unwrap_or("");
    let version_text = &term[operator.len()..];
    if operator.is_empty() {
        if version_text == "*" || version_text.to_lowercase() == "x" {
            return Some(Box::new(|_| true));
        }
        if let Some(rest) = version_text.strip_prefix('^') {
            return caret(rest);
        }
        if let Some(rest) = version_text.strip_prefix('~') {
            return tilde(rest);
        }
        if WILDCARD_TEXT.is_match(version_text) {
            return wildcard(version_text);
        }
    }
    let target = parse_php_version(version_text).ok().flatten()?;
    Some(predicate_for(operator, target))
}

fn parse_and_group(group: &str) -> Option<Predicate> {
    let with_hyphens = HYPHEN.replace_all(group, "\u{0}${1}\u{0}${2}\u{0}");
    let normalized = SPACED_OP.replace_all(&with_hyphens, "$1");
    let terms: Vec<&str> = SPLIT_TERMS
        .split(&normalized)
        .filter(|term| !term.is_empty())
        .collect();
    if terms.is_empty() {
        return None;
    }
    let mut predicates = Vec::new();
    for term in terms {
        predicates.push(parse_term(term)?);
    }
    Some(Box::new(move |version| {
        predicates.iter().all(|predicate| predicate(version))
    }))
}

fn parse_composer_constraint(constraint: &str) -> Option<Predicate> {
    let text = js_trim(constraint);
    if text.is_empty() {
        return None;
    }
    let mut predicates = Vec::new();
    for group in ALTERNATIVE.split(text) {
        predicates.push(parse_and_group(group)?);
    }
    Some(Box::new(move |version| {
        predicates.iter().any(|predicate| predicate(version))
    }))
}

pub fn matches_composer_constraint(constraint: &str, version: &str) -> CoreResult<Option<bool>> {
    let Some(target) = parse_php_version(version)? else {
        return Ok(None);
    };
    let Some(predicate) = parse_composer_constraint(constraint) else {
        return Ok(None);
    };
    Ok(Some(predicate(&target)))
}

struct LockPackage {
    name: String,
    version: String,
    dev: bool,
    constraint: String,
    line: f64,
}

fn node_kind(node: Option<&Value>) -> Option<&str> {
    node?.get("kind").and_then(Value::as_str)
}

fn packages_from(section: Option<&Value>, dev: bool) -> CoreResult<Vec<Value>> {
    let Some(section) = section else {
        return Ok(Vec::new());
    };
    if node_kind(Some(section)) != Some("array") {
        return Ok(Vec::new());
    }
    let mut packages = Vec::new();
    for item in section
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if node_kind(Some(item)) != Some("object") {
            continue;
        }
        let Some(name_node) =
            member(Some(item), "name")?.and_then(|entry| entry.get("value").cloned())
        else {
            continue;
        };
        let require = member(Some(item), "require")?;
        let php = member(require.as_ref().and_then(|entry| entry.get("value")), "php")?
            .and_then(|entry| entry.get("value").cloned());
        if node_kind(Some(&name_node)) != Some("string")
            || node_kind(php.as_ref()) != Some("string")
        {
            continue;
        }
        let name = name_node.get("value").and_then(Value::as_str).unwrap_or("");
        let constraint = js_trim(
            php.as_ref()
                .and_then(|node| node.get("value"))
                .and_then(Value::as_str)
                .unwrap_or(""),
        )
        .to_owned();
        if constraint.is_empty() || constraint.contains("${") {
            continue;
        }
        let version = member(Some(item), "version")?.and_then(|entry| entry.get("value").cloned());
        let version = version
            .as_ref()
            .filter(|node| node_kind(Some(node)) == Some("string"))
            .and_then(|node| node.get("value"))
            .and_then(Value::as_str)
            .map(js_trim)
            .unwrap_or("")
            .to_owned();
        let line = require
            .as_ref()
            .and_then(|entry| entry.get("keyLine"))
            .and_then(Value::as_f64)
            .or_else(|| {
                php.as_ref()
                    .and_then(|node| node.get("line"))
                    .and_then(Value::as_f64)
            })
            .unwrap_or(0.0);
        packages.push(json!({
            "name": name,
            "version": version,
            "dev": dev,
            "constraint": constraint,
            "line": line,
        }));
    }
    Ok(packages)
}

fn lock_packages(entries: &[Value]) -> Vec<LockPackage> {
    entries
        .iter()
        .map(|entry| LockPackage {
            name: entry
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            version: entry
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            dev: entry.get("dev").and_then(Value::as_bool).unwrap_or(false),
            constraint: entry
                .get("constraint")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            line: entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
        })
        .collect()
}

fn platform_php(root: &Value, key: &str) -> CoreResult<Option<(String, f64)>> {
    let Some(section) = member(Some(root), key)? else {
        return Ok(None);
    };
    let php = member(section.get("value"), "php")?.and_then(|entry| entry.get("value").cloned());
    if node_kind(php.as_ref()) != Some("string") {
        return Ok(None);
    }
    let constraint = js_trim(
        php.as_ref()
            .and_then(|node| node.get("value"))
            .and_then(Value::as_str)
            .unwrap_or(""),
    )
    .to_owned();
    if constraint.is_empty() || constraint.contains("${") {
        return Ok(None);
    }
    let line = section
        .get("keyLine")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    Ok(Some((constraint, line)))
}

fn read_text(root: &str, name: &str) -> CoreResult<Option<String>> {
    let path = resolve_path(root, &[name]);
    let read = match read_bounded_file(&path) {
        Ok(Some(value)) => value,
        Ok(None) | Err(_) => return Ok(None),
    };
    if read.get("skipped").is_some() {
        return Ok(None);
    }
    Ok(read
        .get("contents")
        .and_then(Value::as_str)
        .map(str::to_owned))
}

fn target_versions(version: &str) -> CoreResult<Option<Vec<String>>> {
    let Some(parsed) = parse_php_version(version)? else {
        return Ok(None);
    };
    let segments = numeric_segments(version);
    if segments >= 3 {
        return Ok(Some(vec![js_trim(version).to_owned()]));
    }
    let major = parsed.parts[0] as i64;
    let minor = parsed.parts[1] as i64;
    Ok(Some(if segments == 2 {
        vec![format!("{major}.{minor}.0"), format!("{major}.{minor}.99")]
    } else {
        vec![format!("{major}.0.0"), format!("{major}.99.99")]
    }))
}

struct PhpRequirement {
    level: &'static str,
    subject: String,
    path: &'static str,
    line: f64,
    field: &'static str,
    kind: &'static str,
    constraint: String,
    requirement: String,
}

fn judge(
    requirement: &PhpRequirement,
    target: &Value,
    candidates: &[String],
) -> CoreResult<Option<Value>> {
    let mut outcomes = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        outcomes.push(matches_composer_constraint(
            &requirement.constraint,
            candidate,
        )?);
    }
    let target_version = target.get("version").and_then(Value::as_str).unwrap_or("");
    let evidence = json!({"kind": requirement.kind, "value": format!("{}: {}", requirement.field, requirement.constraint)});
    if outcomes.iter().any(Option::is_none) {
        return Ok(Some(json!({
            "analyzer": ANALYZER_ID,
            "level": "unknown",
            "subject": requirement.subject,
            "path": requirement.path,
            "line": requirement.line,
            "reason": format!("The constraint {} in {} is not one this analyzer understands, so support for PHP {target_version} is unknown.", requirement.constraint, requirement.field),
            "evidence": evidence,
        })));
    }
    if outcomes.iter().any(|outcome| outcome == &Some(true)) {
        return Ok(None);
    }
    Ok(Some(json!({
        "analyzer": ANALYZER_ID,
        "level": requirement.level,
        "subject": requirement.subject,
        "path": requirement.path,
        "line": requirement.line,
        "reason": format!("{} {}, which excludes PHP {target_version}.", requirement.requirement, requirement.constraint),
        "evidence": evidence,
    })))
}

fn package_requirement(declaration: &LockPackage) -> PhpRequirement {
    let subject = if declaration.version.is_empty() {
        declaration.name.clone()
    } else {
        format!("{}@{}", declaration.name, declaration.version)
    };
    PhpRequirement {
        level: if declaration.dev {
            "warning"
        } else {
            "blocker"
        },
        requirement: format!("{subject} requires php"),
        subject,
        path: LOCKFILE,
        line: declaration.line,
        field: "require.php",
        kind: "lockfile",
        constraint: declaration.constraint.clone(),
    }
}

fn lock_issues(lock: &Value, target: &Value, candidates: &[String]) -> CoreResult<Vec<Value>> {
    let mut issues = Vec::new();
    let mut seen = HashSet::new();
    let packages = member(Some(lock), "packages")?.and_then(|entry| entry.get("value").cloned());
    let packages_dev =
        member(Some(lock), "packages-dev")?.and_then(|entry| entry.get("value").cloned());
    let mut declarations = lock_packages(&packages_from(packages.as_ref(), false)?);
    declarations.extend(lock_packages(&packages_from(packages_dev.as_ref(), true)?));
    for declaration in declarations {
        let key = format!(
            "{}\u{0}{}\u{0}{}",
            declaration.name, declaration.version, declaration.constraint
        );
        if !seen.insert(key) {
            continue;
        }
        if let Some(issue) = judge(&package_requirement(&declaration), target, candidates)? {
            issues.push(issue);
        }
    }
    issues.extend(platform_issues(lock, target, candidates)?);
    Ok(issues)
}

fn platform_issues(lock: &Value, target: &Value, candidates: &[String]) -> CoreResult<Vec<Value>> {
    let mut issues = Vec::new();
    for (key, field) in [
        ("platform", "platform.php"),
        ("platform-overrides", "platform-overrides.php"),
    ] {
        let Some((constraint, line)) = platform_php(lock, key)? else {
            continue;
        };
        let requirement = PhpRequirement {
            level: "blocker",
            subject: field.to_owned(),
            path: LOCKFILE,
            line,
            field,
            kind: "lockfile",
            constraint,
            requirement: format!("The lockfile records {field}"),
        };
        if let Some(issue) = judge(&requirement, target, candidates)? {
            issues.push(issue);
        }
    }
    Ok(issues)
}

fn manifest_issues(
    manifest_text: Option<&str>,
    target: &Value,
    candidates: &[String],
) -> CoreResult<Vec<Value>> {
    let Some(manifest_text) = manifest_text else {
        return Ok(Vec::new());
    };
    let mut issues = Vec::new();
    for declaration in parse_composer_json(manifest_text)? {
        if declaration.get("kind").and_then(Value::as_str) != Some("require-php") {
            continue;
        }
        let requirement = PhpRequirement {
            level: "blocker",
            subject: MANIFEST.to_owned(),
            path: MANIFEST,
            line: declaration
                .get("line")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            field: "require.php",
            kind: "manifest",
            constraint: declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            requirement: format!("{MANIFEST} requires php"),
        };
        if let Some(issue) = judge(&requirement, target, candidates)? {
            issues.push(issue);
        }
    }
    Ok(issues)
}

pub fn applies(root: &str) -> CoreResult<bool> {
    Ok(std::fs::metadata(resolve_path(root, &[LOCKFILE]))
        .map(|metadata| metadata.is_file())
        .unwrap_or(false))
}

pub fn analyze(root: &str, target: &Value) -> CoreResult<Vec<Value>> {
    if target.get("runtime").and_then(Value::as_str) != Some("php") {
        return Ok(Vec::new());
    }
    let version = target.get("version").and_then(Value::as_str).unwrap_or("");
    let Some(candidates) = target_versions(version)? else {
        return Ok(Vec::new());
    };
    let mut issues = Vec::new();
    if let Some(lock_text) = read_text(root, LOCKFILE)?
        && let Some(lock) = read_json_lines(&lock_text, &json!({"comments": false}))?
        && node_kind(Some(&lock)) == Some("object")
    {
        issues.extend(lock_issues(&lock, target, &candidates)?);
    }
    issues.extend(manifest_issues(
        read_text(root, MANIFEST)?.as_deref(),
        target,
        &candidates,
    )?);
    Ok(issues)
}

pub fn parse_php_version_json(text: &str) -> CoreResult<Option<Value>> {
    parse_php_version_value(text)
}

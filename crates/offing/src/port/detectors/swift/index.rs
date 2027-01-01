//! Port of `src/detectors/swift/index.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::special_support::{
    DeferredSpecialUsage, SpecialUsageBoundary, unclassified_reference,
};
use crate::port::detectors::swift::parse_package_resolved::parse_package_resolved;
use crate::port::detectors::swift::parse_package_swift::parse_package_swift;
use crate::port::detectors::swift::parse_swift_toolchain::{
    parse_swift_version, parse_xcode_version,
};
use crate::port::detectors::swift::parse_xcode_project::parse_xcode_project_ios_deployment_targets;
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, SourceUsageAnalysis, SourceUsageContract,
};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::path::Path;
use std::sync::LazyLock;
use velella_ebb::purl::purl_identity;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 11] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const SWIFT_FILES: [&str; 4] = [
    "Package.swift",
    "Package.resolved",
    ".swift-version",
    ".xcode-version",
];
const XCODE_PROJECT_FILE: &str = "project.pbxproj";
const XCODE_PURL: &str = "pkg:generic/xcode";
const SWIFT_PURL: &str = "pkg:generic/swift";
const IOS_PURL: &str = "pkg:generic/ios";
static GIT_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.git$").expect("git suffix"));

fn swift_files(root: &str) -> Vec<String> {
    fn walk(directory: &Path, depth: usize, files: &mut Vec<String>) {
        if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
            return;
        }
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut entries: Vec<(String, std::path::PathBuf, std::fs::FileType)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let file_type = entry.file_type().ok()?;
                Some((name, entry.path(), file_type))
            })
            .collect();
        entries.sort_by(|left, right| locale_compare(&left.0, &right.0));
        let xcode_directory = directory
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".xcodeproj"));
        for (name, path, file_type) in entries {
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                    walk(&path, depth + 1, files);
                }
            } else if file_type.is_file()
                && (SWIFT_FILES.contains(&name.as_str())
                    || (name == XCODE_PROJECT_FILE && xcode_directory))
            {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    let mut files = Vec::new();
    walk(Path::new(root), 0, &mut files);
    files
}

pub fn swift_files_typed(root: &str) -> Vec<String> {
    swift_files(root)
}

fn strip_git_suffix(text: &str) -> String {
    GIT_SUFFIX.replace(text, "").into_owned()
}

fn percent_encode_path(path: &str) -> String {
    let mut output = String::new();
    for character in path.chars() {
        if character == '%'
            || (character.is_ascii_graphic()
                && !matches!(character, '"' | '#' | '<' | '>' | '?' | '`' | '{' | '}'))
        {
            output.push(character);
        } else {
            for byte in character.to_string().as_bytes() {
                output.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    output
}

fn is_single_dot(segment: &str) -> bool {
    segment == "." || segment.eq_ignore_ascii_case("%2e")
}

fn is_double_dot(segment: &str) -> bool {
    segment == ".."
        || segment.eq_ignore_ascii_case(".%2e")
        || segment.eq_ignore_ascii_case("%2e.")
        || segment.eq_ignore_ascii_case("%2e%2e")
}

fn normalize_url_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let mut output: Vec<String> = Vec::new();
    for (index, segment) in parts.iter().enumerate() {
        let last = index + 1 == parts.len();
        if index == 0 && segment.is_empty() {
            continue;
        }
        if is_single_dot(segment) {
            if last {
                output.push(String::new());
            }
        } else if is_double_dot(segment) {
            output.pop();
            if last {
                output.push(String::new());
            }
        } else {
            output.push((*segment).to_owned());
        }
    }
    format!("/{}", output.join("/"))
}

fn parse_port(text: &str) -> Option<Option<u32>> {
    if text.is_empty() {
        return Some(None);
    }
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let port = text.parse::<u32>().ok()?;
    (port <= 65_535).then_some(Some(port))
}

/// Parse the subset of URL semantics the baseline uses for SwiftPM package URLs.
///
/// shortcut: IDN hostnames are lowercased rather than UTS-46/punycode-normalized like WHATWG URL;
/// add an IDNA dependency when SwiftPM fixtures or rules need internationalized hosts.
pub fn package_key(url: &str) -> Option<String> {
    let cleaned: String = url
        .chars()
        .filter(|character| !matches!(character, '\t' | '\n' | '\r'))
        .collect();
    let trimmed = cleaned.trim_matches(|character: char| character <= ' ');
    let (scheme, after_colon) = trimmed.split_once(':')?;
    let is_https = if scheme.eq_ignore_ascii_case("https") {
        true
    } else if scheme.eq_ignore_ascii_case("http") {
        false
    } else {
        return None;
    };
    let rest = after_colon.trim_start_matches(['/', '\\']);
    let authority_end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    if host_port.is_empty() {
        return None;
    }
    let (host_raw, port) = if let Some(stripped) = host_port.strip_prefix('[') {
        let close = stripped.find(']')?;
        let host = format!("[{}]", &stripped[..close]);
        let remainder = &stripped[close + 1..];
        let port = match remainder.strip_prefix(':') {
            Some(port) => parse_port(port)?,
            None if remainder.is_empty() => None,
            None => return None,
        };
        (host, port)
    } else if let Some((host, port)) = host_port.rsplit_once(':') {
        if host.contains(':') {
            return None;
        }
        (host.to_owned(), parse_port(port)?)
    } else {
        (host_port.to_owned(), None)
    };
    if host_raw.is_empty()
        || host_raw
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return None;
    }
    let host = host_raw.to_lowercase();
    let default_port = if is_https { 443 } else { 80 };
    let host = match port {
        Some(port) if port == default_port => host,
        Some(port) => format!("{host}:{port}"),
        None => host,
    };
    let after = &rest[authority_end..];
    let raw_path = if after.is_empty() {
        "/"
    } else if after.starts_with('/') || after.starts_with('\\') {
        let path_part = &after[1..];
        let end = path_part.find(['?', '#']).unwrap_or(path_part.len());
        &path_part[..end]
    } else {
        "/"
    };
    let path_with_slashes = format!("/{}", raw_path.replace('\\', "/"));
    let normalized = normalize_url_path(&path_with_slashes);
    let encoded = percent_encode_path(&normalized);
    let path = strip_git_suffix(encoded.trim_end_matches('/'));
    if path.is_empty() {
        return None;
    }
    Some(normalize_swift_key(&format!("{host}{path}")))
}

pub fn normalize_swift_key(value: &str) -> String {
    format!("pkg:swift/{}", value.to_lowercase())
}

pub fn swift_rule_key(canonical: &str) -> Option<String> {
    let lower = canonical.to_lowercase();
    if !lower.starts_with("pkg:swift/") {
        return None;
    }
    let suffix = &canonical["pkg:swift/".len()..];
    Some(normalize_swift_key(&strip_git_suffix(suffix)))
}

pub fn display_name(key: &str) -> String {
    key.rsplit('/').next().unwrap_or(key).to_owned()
}

pub fn rules_by_purl(rules: &[Value]) -> CoreResult<Value> {
    let mut map = Map::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(identity) = purl_identity(purl) else {
            continue;
        };
        let key = swift_rule_key(&identity).unwrap_or(identity);
        let entry = map.entry(key).or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(items) = entry {
            items.push(rule.clone());
        }
    }
    Ok(Value::Object(map))
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> Option<Value> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Some(rule.clone()),
            _ => continue,
        }
    }
    None
}

pub fn covers_every_version(rule: &Value) -> bool {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    velella_ebb::vers::parse_vers_lenient(vers).is_ok_and(|parsed| parsed.all)
}

struct SwiftScan {
    by_purl: Map<String, Value>,
    findings: Vec<DetectorFinding>,
    usage_contracts: Vec<(String, Value)>,
}

fn rules_for<'a>(scan: &'a SwiftScan, purl: &str) -> Vec<&'a Value> {
    scan.by_purl
        .get(purl)
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default()
}

fn rule_summary(rule: &Value) -> &str {
    rule.get("summary").and_then(Value::as_str).unwrap_or("")
}

fn report(
    scan: &mut SwiftScan,
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<()> {
    let finding = rule_finding(rule, path, line, summary)?;
    let usage_len = rule
        .get("usage")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if usage_len > 0 {
        scan.usage_contracts
            .push((finding.id.clone(), rule.clone()));
    }
    scan.findings.push(finding);
    Ok(())
}

fn report_match(
    scan: &mut SwiftScan,
    rule: Option<Value>,
    path: &str,
    line: f64,
    prefix: &str,
) -> CoreResult<()> {
    if let Some(rule) = rule {
        let summary = format!("{prefix}. {}", rule_summary(&rule));
        report(scan, &rule, path, line, &summary)?;
    }
    Ok(())
}

fn scan_xcode_version(scan: &mut SwiftScan, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_xcode_version(contents)? {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let rules: Vec<Value> = rules_for(scan, XCODE_PURL).into_iter().cloned().collect();
        let rule = first_matching_rule(&rules, value);
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} pins Xcode {value}"),
        )?;
    }
    Ok(())
}

fn scan_swift_version(scan: &mut SwiftScan, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_swift_version(contents)? {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let rules: Vec<Value> = rules_for(scan, SWIFT_PURL).into_iter().cloned().collect();
        let rule = first_matching_rule(&rules, value);
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} pins Swift {value}"),
        )?;
    }
    Ok(())
}

fn scan_package_dependency(
    scan: &mut SwiftScan,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let url = declaration.get("url").and_then(Value::as_str).unwrap_or("");
    let Some(key) = package_key(url) else {
        return Ok(());
    };
    let requirement = declaration
        .get("requirement")
        .and_then(Value::as_str)
        .unwrap_or("");
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let rules: Vec<Value> = rules_for(scan, &key).into_iter().cloned().collect();
    if requirement == "exact" {
        let rule = first_matching_rule(&rules, value);
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} pins {} {value}", display_name(&key)),
        )?;
    } else {
        let rule = rules
            .iter()
            .find(|rule| covers_every_version(rule))
            .cloned();
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} requires {} from {value}", display_name(&key)),
        )?;
    }
    Ok(())
}

fn scan_package_swift(scan: &mut SwiftScan, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_package_swift(contents)? {
        if declaration.get("kind").and_then(Value::as_str) == Some("tools-version") {
            let value = declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("");
            let line = declaration
                .get("line")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let rules: Vec<Value> = rules_for(scan, SWIFT_PURL).into_iter().cloned().collect();
            let rule = first_matching_rule(&rules, value);
            report_match(
                scan,
                rule,
                path,
                line,
                &format!("{path} declares swift-tools-version {value}"),
            )?;
        } else {
            scan_package_dependency(scan, path, &declaration)?;
        }
    }
    Ok(())
}

fn scan_project_file(scan: &mut SwiftScan, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_xcode_project_ios_deployment_targets(contents)? {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let rules: Vec<Value> = rules_for(scan, IOS_PURL).into_iter().cloned().collect();
        let rule = first_matching_rule(&rules, value);
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} sets IPHONEOS_DEPLOYMENT_TARGET {value} on an app target"),
        )?;
    }
    Ok(())
}

fn scan_package_resolved(scan: &mut SwiftScan, path: &str, contents: &str) -> CoreResult<()> {
    for pin in parse_package_resolved(contents)? {
        let identity = pin.get("identity").and_then(Value::as_str).unwrap_or("");
        let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
        let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let Some(key) = pin
            .get("location")
            .and_then(Value::as_str)
            .and_then(package_key)
        else {
            continue;
        };
        let rules: Vec<Value> = rules_for(scan, &key).into_iter().cloned().collect();
        let rule = first_matching_rule(&rules, value);
        report_match(
            scan,
            rule,
            path,
            line,
            &format!("{path} resolves {identity} {value}"),
        )?;
    }
    Ok(())
}

fn scan_file(scan: &mut SwiftScan, root: &str, file: &str) -> CoreResult<()> {
    let name = Path::new(file)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if !matches!(
        name,
        ".xcode-version"
            | ".swift-version"
            | "Package.swift"
            | XCODE_PROJECT_FILE
            | "Package.resolved"
    ) {
        return Ok(());
    }
    let Ok(bytes) = std::fs::read(file) else {
        return Ok(());
    };
    let contents = String::from_utf8_lossy(&bytes).into_owned();
    let path = relative_posix(root, file)?;
    match name {
        ".xcode-version" => scan_xcode_version(scan, &path, &contents),
        ".swift-version" => scan_swift_version(scan, &path, &contents),
        "Package.swift" => scan_package_swift(scan, &path, &contents),
        XCODE_PROJECT_FILE => scan_project_file(scan, &path, &contents),
        "Package.resolved" => scan_package_resolved(scan, &path, &contents),
        _ => Ok(()),
    }
}

fn attach_usages(
    root: &str,
    scan: &mut SwiftScan,
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<Vec<crate::types::DetectorUnclassifiedReference>> {
    let mut unclassified = Vec::new();
    if scan.usage_contracts.is_empty() {
        return Ok(unclassified);
    }
    let contracts: Vec<SourceUsageContract> = scan
        .usage_contracts
        .iter()
        .map(|(id, rule)| {
            serde_json::from_value(json!({
                "id": id,
                "matchers": rule.get("usage").cloned().unwrap_or_else(|| json!([])),
            }))
            .map_err(|error| JsError::error(error.to_string()))
        })
        .collect::<Result<_, _>>()?;
    let analyses: std::collections::HashMap<String, SourceUsageAnalysis> = boundary
        .analyze(root, &contracts, None)?
        .into_iter()
        .map(|analysis: SourceUsageAnalysis| (analysis.contract_id.clone(), analysis))
        .collect();
    for finding in scan.findings.iter_mut() {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    for reference in boundary.find_swift_dynamic_references(root)? {
        unclassified.push(unclassified_reference("swift", &reference));
    }
    Ok(unclassified)
}

pub fn compare_findings(left: &DetectorFinding, right: &DetectorFinding) -> f64 {
    if left.location.path != right.location.path {
        return if left
            .location
            .path
            .encode_utf16()
            .cmp(right.location.path.encode_utf16())
            .is_lt()
        {
            -1.0
        } else {
            1.0
        };
    }
    let line = left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0);
    if line != 0.0 {
        return line;
    }
    match locale_compare(&left.id, &right.id) {
        std::cmp::Ordering::Less => -1.0,
        std::cmp::Ordering::Greater => 1.0,
        std::cmp::Ordering::Equal => 0.0,
    }
}

pub fn analyze_with_rules_and_usage(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = swift_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = match rules_by_purl(rules)? {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    let mut scan = SwiftScan {
        by_purl,
        findings: Vec::new(),
        usage_contracts: Vec::new(),
    };
    for file in files {
        scan_file(&mut scan, &context.root, &file)?;
    }
    let unclassified = attach_usages(&context.root, &mut scan, boundary)?;
    scan.findings.sort_by(|left, right| {
        compare_findings(left, right)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(DetectorAnalysis {
        findings: scan.findings,
        unclassified,
    })
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_with_rules_and_usage(context, rules, &DeferredSpecialUsage)
}

pub fn analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let data = load_data_file("registry/swift.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    analyze_with_rules(context, &rules)
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(analyze(context)?.findings)
}

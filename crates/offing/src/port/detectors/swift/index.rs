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
use velella_ebb::validate::js::url as parse_js_url;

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

fn parse_ipv4_number(part: &str) -> Option<u64> {
    if part.is_empty() {
        return None;
    }
    let (radix, digits) =
        if let Some(rest) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            (16, rest)
        } else if part.len() >= 2 && part.starts_with('0') {
            (8, &part[1..])
        } else {
            (10, part)
        };
    if digits.is_empty() {
        return Some(0);
    }
    if !digits.chars().all(|character| character.is_digit(radix)) {
        return None;
    }
    u64::from_str_radix(digits, radix).ok()
}

fn ends_in_number(part: &str) -> bool {
    if part.is_empty() {
        return false;
    }
    part.bytes().all(|byte| byte.is_ascii_digit()) || parse_ipv4_number(part).is_some()
}

fn parse_ipv4(parts: &[&str]) -> Option<String> {
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let numbers = parts
        .iter()
        .map(|part| parse_ipv4_number(part))
        .collect::<Option<Vec<_>>>()?;
    let (last, rest) = numbers.split_last()?;
    if rest.iter().any(|number| *number > 255) {
        return None;
    }
    let limit = 1_u64 << (8 * (5 - numbers.len() as u32));
    if *last >= limit {
        return None;
    }
    let mut ipv4 = *last;
    for (index, number) in rest.iter().enumerate() {
        ipv4 = ipv4.checked_add(number * 256_u64.pow(3 - index as u32))?;
    }
    Some(format!(
        "{}.{}.{}.{}",
        (ipv4 >> 24) & 255,
        (ipv4 >> 16) & 255,
        (ipv4 >> 8) & 255,
        ipv4 & 255
    ))
}

fn canonical_domain(host: &str) -> Option<String> {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.last().is_some_and(|part| ends_in_number(part)) {
        return parse_ipv4(&parts);
    }
    Some(host.to_owned())
}

fn format_ipv6(address: std::net::Ipv6Addr) -> String {
    let segments = address.segments();
    let (mut best_start, mut best_len) = (0_usize, 0_usize);
    let mut index = 0;
    while index < segments.len() {
        if segments[index] != 0 {
            index += 1;
            continue;
        }
        let start = index;
        while index < segments.len() && segments[index] == 0 {
            index += 1;
        }
        if index - start > best_len {
            best_start = start;
            best_len = index - start;
        }
    }
    if best_len < 2 {
        return segments
            .iter()
            .map(|segment| format!("{segment:x}"))
            .collect::<Vec<_>>()
            .join(":");
    }
    let prefix = segments[..best_start]
        .iter()
        .map(|segment| format!("{segment:x}"))
        .collect::<Vec<_>>()
        .join(":");
    let suffix = segments[best_start + best_len..]
        .iter()
        .map(|segment| format!("{segment:x}"))
        .collect::<Vec<_>>()
        .join(":");
    match (prefix.is_empty(), suffix.is_empty()) {
        (true, true) => "::".to_owned(),
        (true, false) => format!("::{suffix}"),
        (false, true) => format!("{prefix}::"),
        (false, false) => format!("{prefix}::{suffix}"),
    }
}

fn canonical_host(host: &str) -> Option<String> {
    if let Some(stripped) = host.strip_prefix('[') {
        let close = stripped.find(']')?;
        let inner = &stripped[..close];
        let suffix = &stripped[close + 1..];
        let address: std::net::Ipv6Addr = inner.parse().ok()?;
        return Some(format!("[{}]{}", format_ipv6(address), suffix));
    }
    let (name, suffix) = match host.rsplit_once(':') {
        Some((name, port)) => (name, format!(":{port}")),
        None => (host, String::new()),
    };
    Some(format!("{}{}", canonical_domain(name)?, suffix))
}

/// Parse the SwiftPM package URL semantics the baseline reads through `new URL` and `packageKey`.
///
/// shortcut: IDN labels use the shared URL helper's RFC 3492 encoder without full UTS-46 mapping;
/// add an IDNA crate if a registry rule or fixture needs UTS-46 normalization.
pub fn package_key(url: &str) -> Option<String> {
    let parsed = parse_js_url(url)?;
    if parsed.protocol != "https:" && parsed.protocol != "http:" {
        return None;
    }
    let path = strip_git_suffix(parsed.path.trim_end_matches('/'));
    if path.is_empty() {
        return None;
    }
    let host = canonical_host(&parsed.host)?;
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

fn analyze_files_with_rules_and_usage(
    context: &DetectorContext,
    files: Vec<String>,
    rules: &[Value],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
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

pub fn analyze_with_rules_and_usage(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    analyze_files_with_rules_and_usage(context, swift_files(&context.root), rules, boundary)
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_with_rules_and_usage(context, rules, &DeferredSpecialUsage)
}

pub fn analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let files = swift_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let data = load_data_file("registry/swift.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    analyze_files_with_rules_and_usage(context, files, &rules, &DeferredSpecialUsage)
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(analyze(context)?.findings)
}

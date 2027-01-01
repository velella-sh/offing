//! Port of `src/detectors/php/index.ts`.

use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, locale_cmp, mise_declarations_with, resolve_path,
};
use crate::port::detectors::php::parse_composer_json::parse_composer_json;
use crate::port::detectors::php::parse_composer_lock::parse_composer_lock;
use crate::port::detectors::php::parse_drupal_info::parse_drupal_info;
use crate::port::detectors::php::parse_php_constraint::allowed_php_lines;
use crate::port::detectors::php::parse_php_runtime::{
    PINNED_PHP_VERSION, parse_php_version, parse_tool_versions,
};
use crate::port::detectors::php::parse_wordpress::{
    parse_wordpress_plugin, parse_wordpress_readme, parse_wordpress_version,
};
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::port::version_ceiling::{ceiling_rule, containing_rule};
use crate::port::version_files::mise::MISE_FILE_NAMES;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceUsageContract,
};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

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
const RUNTIME_PURL: &str = "pkg:generic/php";
const COMPOSER_PURL_PREFIX: &str = "pkg:composer/";
const DRUPAL_CORE: &str = "drupal/core";
const WORDPRESS_PURL: &str = "pkg:github/wordpress/wordpress-develop";
const WORDPRESS_README: &str = "readme.txt";
const MAGENTO_PURL: &str = "pkg:github/magento/magento2";
const MAGENTO_COMMUNITY: &str = "magento/product-community-edition";
const MAGENTO_ENTERPRISE: &str = "magento/product-enterprise-edition";
static DRUPAL_INFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.info(?:\.yml)?$").expect("drupal info"));
static WORDPRESS_PLUGINS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)wp-content/(?:mu-)?plugins(?:/[^/]+)?$").expect("wordpress plugins")
});

fn is_drupal_core_package(name: &str) -> bool {
    name == DRUPAL_CORE || name == "drupal/core-recommended"
}

fn php_file_name(name: &str) -> bool {
    matches!(
        name,
        ".php-version" | ".tool-versions" | "composer.json" | "composer.lock"
    ) || MISE_FILE_NAMES.contains(name)
}

pub fn is_declaration_file(directory: &str, name: &str, plugin: bool, vendored: bool) -> bool {
    if php_file_name(name) || name == WORDPRESS_README {
        return true;
    }
    if name.ends_with(".php") {
        return plugin
            || (name == "version.php"
                && std::path::Path::new(directory)
                    .file_name()
                    .and_then(|value| value.to_str())
                    == Some("wp-includes"));
    }
    !vendored && DRUPAL_INFO.is_match(name)
}

fn walk(root: &str, files: &mut Vec<String>, directory: &str, depth: usize, vendored: bool) {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
        return;
    }
    let Ok(read) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            file_type.is_dir(),
            file_type.is_file(),
            file_type.is_symlink(),
        ));
    }
    let relative = relative_posix(root, directory).unwrap_or_default();
    let plugin = depth == 0
        || entries
            .iter()
            .any(|(name, _, _, _)| name == WORDPRESS_README)
        || WORDPRESS_PLUGINS.is_match(&relative);
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    for (name, is_directory, is_file, is_symlink) in entries {
        if is_symlink {
            continue;
        }
        if is_directory {
            if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(
                    root,
                    files,
                    &resolve_path(directory, &[&name]),
                    depth + 1,
                    vendored || name == "core" || name == "contrib",
                );
            }
        } else if is_file && is_declaration_file(directory, &name, plugin, vendored) {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn php_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(root, &mut files, root, 0, false);
    Ok(files)
}

pub fn runtime_version(value: &str) -> String {
    value.strip_prefix("php-").unwrap_or(value).to_owned()
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> CoreResult<Option<Value>> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Ok(Some(rule.clone())),
            _ => continue,
        }
    }
    Ok(None)
}

pub fn covers_every_version(rule: &Value) -> CoreResult<bool> {
    let Some(vers) = rule.get("vers").and_then(Value::as_str) else {
        return Ok(false);
    };
    match velella_ebb::vers::parse_vers_lenient(vers) {
        Ok(parsed) => Ok(parsed.all),
        Err(_) => Ok(false),
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (
                char::from(bytes[index + 1]).to_digit(16),
                char::from(bytes[index + 2]).to_digit(16),
            )
        {
            out.push((high * 16 + low) as u8);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub struct IndexedRules {
    pub runtime_rules: Vec<Value>,
    pub package_rules: IndexMap<String, Vec<Value>>,
    pub wordpress_rules: Vec<Value>,
    pub magento_rules: Vec<Value>,
}

pub fn index_rules(rules: &[Value]) -> CoreResult<IndexedRules> {
    let mut package_rules: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Some(rest) = purl.strip_prefix(COMPOSER_PURL_PREFIX) else {
            continue;
        };
        let name = percent_decode(rest);
        package_rules.entry(name).or_default().push(rule.clone());
    }
    let wordpress_identity = velella_ebb::purl::purl_identity(WORDPRESS_PURL)
        .map_err(|error| JsError::error(error.message))?;
    let magento_identity = velella_ebb::purl::purl_identity(MAGENTO_PURL)
        .map_err(|error| JsError::error(error.message))?;
    let runtime_rules = rules
        .iter()
        .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(RUNTIME_PURL))
        .cloned()
        .collect();
    let mut wordpress_rules = Vec::new();
    let mut magento_rules = Vec::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(identity) = velella_ebb::purl::purl_identity(purl) else {
            continue;
        };
        if identity == wordpress_identity {
            wordpress_rules.push(rule.clone());
        }
        if identity == magento_identity {
            magento_rules.push(rule.clone());
        }
    }
    Ok(IndexedRules {
        runtime_rules,
        package_rules,
        wordpress_rules,
        magento_rules,
    })
}

struct ScanState {
    findings: Vec<DetectorFinding>,
    with_usage: Vec<(String, Value)>,
}

fn report_finding(
    state: &mut ScanState,
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<()> {
    let id = format!(
        "{}:{path}:{}",
        rule.get("id").and_then(Value::as_str).unwrap_or(""),
        js_number(line)
    );
    state
        .findings
        .push(rule_finding(rule, path, line, summary)?);
    if rule
        .get("usage")
        .and_then(Value::as_array)
        .is_some_and(|usage| !usage.is_empty())
    {
        state.with_usage.push((id, rule.clone()));
    }
    Ok(())
}

fn report_runtime(
    state: &mut ScanState,
    runtime_rules: &[Value],
    path: &str,
    declaration: &Value,
    verb: &str,
) -> CoreResult<()> {
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let version = runtime_version(value);
    let rule = match first_matching_rule(runtime_rules, &version)? {
        Some(rule) => Some(rule),
        None => end_of_life_ceiling(runtime_rules, &version)?,
    };
    if let Some(rule) = rule {
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        report_finding(
            state,
            &rule,
            path,
            line,
            &format!("{path} {verb} PHP {version}. {summary}"),
        )?;
    }
    Ok(())
}

fn is_retired(rule: &Value) -> bool {
    matches!(
        rule.get("event").and_then(Value::as_str),
        Some("end-of-life" | "end-of-support")
    )
}

fn end_of_life_ceiling(runtime_rules: &[Value], constraint: &str) -> CoreResult<Option<Value>> {
    let Some(lines) = allowed_php_lines(constraint)? else {
        return Ok(None);
    };
    let retired: Vec<Value> = runtime_rules
        .iter()
        .filter(|rule| is_retired(rule))
        .cloned()
        .collect();
    let mut rules = Vec::new();
    for line in &lines {
        let Some(rule) = first_matching_rule(&retired, &format!("{line}.0"))? else {
            return Ok(None);
        };
        rules.push(rule);
    }
    Ok(rules.pop())
}

fn report_drupal_core(
    state: &mut ScanState,
    package_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &Value,
    declares: &str,
) -> CoreResult<()> {
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let rules = package_rules
        .get(DRUPAL_CORE)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    if let Some(rule) = ceiling_rule(rules, value, 0.0, None)? {
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        report_finding(
            state,
            &rule,
            path,
            line,
            &format!("{path} {declares}. {summary}"),
        )?;
    }
    Ok(())
}

fn report_wordpress(
    state: &mut ScanState,
    rules: &IndexedRules,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let kind = declaration
        .get("kind")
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
    let version = if value.split('.').count() == 2 {
        format!("{value}.0")
    } else {
        value.to_owned()
    };
    if kind == "requires-php" {
        let retired: Vec<Value> = rules
            .runtime_rules
            .iter()
            .filter(|rule| is_retired(rule))
            .cloned()
            .collect();
        if let Some(mut rule) = first_matching_rule(&retired, value)? {
            if let Some(object) = rule.as_object_mut() {
                object.insert("severity".to_owned(), json!("low"));
            }
            let summary = rule
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            report_finding(
                state,
                &rule,
                path,
                line,
                &format!("{path} declares PHP {value} as its minimum. {summary}"),
            )?;
        }
        return Ok(());
    }
    let rule = containing_rule(&rules.wordpress_rules, &version)?;
    let declares = if kind == "core" {
        "ships"
    } else {
        "was tested up to"
    };
    if let Some(rule) = rule {
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        report_finding(
            state,
            &rule,
            path,
            line,
            &format!("{path} {declares} WordPress {value}. {summary}"),
        )?;
    }
    Ok(())
}

fn report_magento(
    state: &mut ScanState,
    magento_rules: &[Value],
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let name = declaration
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("");
    if name != MAGENTO_COMMUNITY {
        return Ok(());
    }
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if let Some(rule) = ceiling_rule(magento_rules, value, 1.0, None)? {
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        report_finding(
            state,
            &rule,
            path,
            line,
            &format!("{path} declares {name} {value}. {summary}"),
        )?;
    }
    Ok(())
}

fn report_declared_package(
    state: &mut ScanState,
    package_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let name = declaration
        .get("name")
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
    if is_drupal_core_package(name) {
        report_drupal_core(
            state,
            package_rules,
            path,
            declaration,
            &format!("declares {name} {value}"),
        )?;
    }
    for rule in package_rules.get(name).map(Vec::as_slice).unwrap_or(&[]) {
        if covers_every_version(rule)? {
            let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
            report_finding(
                state,
                rule,
                path,
                line,
                &format!("{path} declares {name} {value}. {summary}"),
            )?;
        }
    }
    Ok(())
}

fn report_resolved_package(
    state: &mut ScanState,
    package_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let name = declaration
        .get("name")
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
    let rules = package_rules.get(name).map(Vec::as_slice).unwrap_or(&[]);
    if let Some(rule) = first_matching_rule(rules, value)? {
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        report_finding(
            state,
            &rule,
            path,
            line,
            &format!("{path} resolves {name} {value}. {summary}"),
        )?;
    }
    Ok(())
}

fn scan_composer_json(
    state: &mut ScanState,
    rules: &IndexedRules,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    for declaration in parse_composer_json(contents)? {
        let kind = declaration
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        if kind == "require-php" {
            report_runtime(state, &rules.runtime_rules, path, &declaration, "requires")?;
        } else if kind == "platform-php" {
            report_runtime(state, &rules.runtime_rules, path, &declaration, "pins")?;
        } else {
            report_declared_package(state, &rules.package_rules, path, &declaration)?;
            report_magento(state, &rules.magento_rules, path, &declaration)?;
            if declaration.get("name").and_then(Value::as_str) == Some(MAGENTO_ENTERPRISE) {
                let name = MAGENTO_ENTERPRISE;
                let value = declaration
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let line = declaration
                    .get("line")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let enterprise = rules
                    .package_rules
                    .get(name)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                if let Some(rule) = ceiling_rule(enterprise, value, 2.0, None)? {
                    let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                    report_finding(
                        state,
                        &rule,
                        path,
                        line,
                        &format!("{path} declares {name} {value}. {summary}"),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn scan_composer_lock(
    state: &mut ScanState,
    rules: &IndexedRules,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    for declaration in parse_composer_lock(contents)? {
        if declaration.get("kind").and_then(Value::as_str) == Some("platform-php") {
            report_runtime(state, &rules.runtime_rules, path, &declaration, "resolves")?;
        } else {
            report_resolved_package(state, &rules.package_rules, path, &declaration)?;
            report_magento(state, &rules.magento_rules, path, &declaration)?;
        }
    }
    Ok(())
}

fn scan_file(
    state: &mut ScanState,
    rules: &IndexedRules,
    name: &str,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    if name == ".php-version" {
        for declaration in parse_php_version(contents)? {
            report_runtime(state, &rules.runtime_rules, path, &declaration, "pins")?;
        }
    } else if name == ".tool-versions" {
        for declaration in parse_tool_versions(contents)? {
            report_runtime(state, &rules.runtime_rules, path, &declaration, "pins")?;
        }
    } else if name == "composer.json" {
        scan_composer_json(state, rules, path, contents)?;
    } else if name == "composer.lock" {
        scan_composer_lock(state, rules, path, contents)?;
    } else if name == WORDPRESS_README || name.ends_with(".php") {
        let declarations = if name == WORDPRESS_README {
            parse_wordpress_readme(contents)?
        } else if path.ends_with("wp-includes/version.php") {
            parse_wordpress_version(contents)?
        } else {
            parse_wordpress_plugin(contents)?
        };
        for declaration in declarations {
            report_wordpress(state, rules, path, &declaration)?;
        }
    } else if let Some(core) = parse_drupal_info(contents)? {
        let value = core.get("value").and_then(Value::as_str).unwrap_or("");
        report_drupal_core(
            state,
            &rules.package_rules,
            path,
            &core,
            &format!("requires Drupal core {value}"),
        )?;
    }
    Ok(())
}

fn usage_matchers(rule: &Value) -> CoreResult<Vec<crate::types::UsageMatcher>> {
    let Some(usage) = rule.get("usage").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    usage
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value(value).map_err(|error| JsError::error(error.to_string()))
        })
        .collect()
}

fn attach_usages(
    root: &str,
    state: &mut ScanState,
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<Vec<DetectorUnclassifiedReference>> {
    if state.with_usage.is_empty() {
        return Ok(Vec::new());
    }
    let mut contracts = Vec::with_capacity(state.with_usage.len());
    for (id, rule) in &state.with_usage {
        contracts.push(SourceUsageContract {
            id: id.clone(),
            matchers: usage_matchers(rule)?,
        });
    }
    let analyses: HashMap<String, crate::types::SourceUsageAnalysis> = boundary
        .analyze(root, &contracts, None)?
        .into_iter()
        .map(|analysis| (analysis.contract_id.clone(), analysis))
        .collect();
    for finding in &mut state.findings {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    let dynamic = boundary.find_php_dynamic_references(root)?;
    let mut references = Vec::with_capacity(dynamic.len());
    for reference in dynamic {
        let path = reference
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let line = reference.get("line").and_then(Value::as_f64);
        let column = reference.get("column").and_then(Value::as_f64);
        references.push(DetectorUnclassifiedReference {
            component: "php".to_owned(),
            reference: reference
                .get("reference")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            reason: reference
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            location: crate::types::SourceLocation {
                path,
                line,
                column,
                json_pointer: None,
            },
        });
    }
    Ok(references)
}

pub fn compare_findings(left: &DetectorFinding, right: &DetectorFinding) -> CoreResult<f64> {
    if left.location.path != right.location.path {
        return Ok(
            if left
                .location
                .path
                .encode_utf16()
                .cmp(right.location.path.encode_utf16())
                .is_lt()
            {
                -1.0
            } else {
                1.0
            },
        );
    }
    let line = left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0);
    if line != 0.0 {
        return Ok(line);
    }
    let id = locale_cmp(&left.id, &right.id);
    Ok(if id.is_lt() {
        -1.0
    } else if id.is_gt() {
        1.0
    } else {
        0.0
    })
}

fn mise_declarations(
    path: &str,
    contents: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>> {
    mise_declarations_with(
        path,
        contents,
        |purl, value, line| {
            if purl != RUNTIME_PURL {
                return None;
            }
            Some(if PINNED_PHP_VERSION.is_match(value) {
                vec![json!({"value": value, "line": line})]
            } else {
                Vec::new()
            })
        },
        unclassified,
    )
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = php_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let mut filtered = Vec::new();
    for rule in rules {
        if is_component_impact_rule(rule)? {
            filtered.push(rule.clone());
        }
    }
    let rules = index_rules(&filtered)?;
    let mut state = ScanState {
        findings: Vec::new(),
        with_usage: Vec::new(),
    };
    let mut unclassified = Vec::new();
    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let path = relative_posix(&context.root, &file)?;
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if MISE_FILE_NAMES.contains(name.as_str()) {
            for declaration in mise_declarations(&path, &contents, &mut unclassified)? {
                report_runtime(
                    &mut state,
                    &rules.runtime_rules,
                    &path,
                    &declaration,
                    "pins",
                )?;
            }
            continue;
        }
        scan_file(&mut state, &rules, &name, &path, &contents)?;
    }
    unclassified.extend(attach_usages(&context.root, &mut state, boundary)?);
    state.findings.sort_by(|left, right| {
        compare_findings(left, right)
            .unwrap_or(0.0)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(DetectorAnalysis {
        findings: state.findings,
        unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/php.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn php_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(php_detector_analyze(context)?.findings)
}

pub fn php_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn php_detector_inputs() -> Value {
    let file_names = vec![
        ".php-version",
        ".tool-versions",
        "mise.toml",
        ".mise.toml",
        "composer.json",
        "composer.lock",
        "*.info",
        "*.info.yml",
        "*.php",
        WORDPRESS_README,
    ];
    json!({
        "fileNames": file_names,
        "sourceExtensions": [".php"],
    })
}

pub fn php_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "php",
        "inputs": php_detector_inputs(),
    }))
}

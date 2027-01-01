//! Port of `src/detectors/terraform/index.ts`.

#[path = "rules.rs"]
pub mod rules;

pub use rules::{
    ProviderSource, provider_purl, provider_source, rule_for_declared, rule_for_partial_version,
};

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use self::rules::{
    PARTIAL_VERSION, REGISTRY_HOST, TERRAFORM_PURL, first_matching_rule, rules_by_purl,
};
use crate::port::collation::locale_compare;
use crate::port::detectors::kubernetes::index::repo_fs;
use crate::port::detectors::terraform::kubernetes::{
    ManagedKubernetesDeclaration, parse_managed_kubernetes,
};
use crate::port::detectors::terraform::parse_lock::parse_terraform_lock;
use crate::port::detectors::terraform::parse_terraform::{
    TerraformDeclaration, TerraformLegacyDeclaration, parse_terraform_file, parse_terraform_legacy,
};
use crate::port::detectors::terraform::parse_version_files::{
    TERRAFORM_VERSION, parse_terraform_version_file, parse_tool_versions_terraform,
};
use crate::port::detectors::terraform::plan::{
    TerraformPlanDeclaration, json_string_lines, parse_terraform_plan_json, plan_declaration_line,
};
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, js_number, js_trim};
use crate::port::rule_finding::rule_finding;
use crate::port::version_files::mise::{
    MISE_FILE_NAMES, MISE_FILES, no_version_data, parse_mise_pins,
};
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs,
    DetectorUnclassifiedReference, SourceLocation,
};
use velella_ebb::purl::purl_identity;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const MAXIMUM_PLAN_FILES: usize = 50;
const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    ".terraform",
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
const INTERPOLATION_RULE_ID: &str = "terraform.syntax.interpolation-only";
const LEGACY_FUNCTION_RULE_ID: &str = "terraform.function.list-map";

static TERRAFORM_VERSION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(TERRAFORM_VERSION).expect("terraform version regex"));
static UNJUDGED_REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(var|local|module)\.").expect("reference regex"));

fn skipped_directory(name: &str) -> bool {
    SKIPPED_DIRECTORIES.contains(&name)
}

fn version_file_name(name: &str) -> bool {
    matches!(
        name,
        ".terraform-version" | ".tool-versions" | ".terraform.lock.hcl"
    ) || MISE_FILE_NAMES.contains(name)
}

/// Whether a file name is a Terraform plan JSON file.
pub fn is_plan_json_file_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".json") && lower.contains("plan")
}

#[derive(Clone, Debug, Default)]
pub struct TerraformScanFiles {
    pub tf_files: Vec<String>,
    pub plan_files: Vec<String>,
}

/// Candidate Terraform and plan files in walk order.
pub fn terraform_files(root: &str) -> TerraformScanFiles {
    let mut tf_files = Vec::new();
    let mut plan_files = Vec::new();
    fn walk(
        directory: &str,
        depth: usize,
        tf_files: &mut Vec<String>,
        plan_files: &mut Vec<String>,
    ) {
        if depth > MAXIMUM_DEPTH {
            return;
        }
        if tf_files.len() >= MAXIMUM_FILES && plan_files.len() >= MAXIMUM_PLAN_FILES {
            return;
        }
        for entry in repo_fs::read_entries(directory) {
            if entry.is_symbolic_link {
                continue;
            }
            if entry.is_directory {
                if !skipped_directory(&entry.name) {
                    walk(&entry.path, depth + 1, tf_files, plan_files);
                }
            } else if entry.is_file {
                let lower = entry.name.to_lowercase();
                if (version_file_name(&entry.name) || lower.ends_with(".tf"))
                    && tf_files.len() < MAXIMUM_FILES
                {
                    tf_files.push(entry.path);
                } else if is_plan_json_file_name(&entry.name)
                    && plan_files.len() < MAXIMUM_PLAN_FILES
                {
                    plan_files.push(entry.path);
                }
            }
        }
    }
    walk(root, 0, &mut tf_files, &mut plan_files);
    TerraformScanFiles {
        tf_files,
        plan_files,
    }
}

struct TerraformScan {
    cli_rules: Vec<Value>,
    by_purl: IndexMap<String, Vec<Value>>,
    legacy_rules: HashMap<String, Value>,
    findings: Vec<DetectorFinding>,
    unclassified: Vec<DetectorUnclassifiedReference>,
}

fn is_legacy_rule(rule: &Value) -> bool {
    matches!(
        rule.get("id").and_then(Value::as_str),
        Some(INTERPOLATION_RULE_ID | LEGACY_FUNCTION_RULE_ID)
    )
}

fn create_scan(rules: &[Value]) -> TerraformScan {
    let by_purl = rules_by_purl(rules);
    let cli_rules = by_purl
        .get(TERRAFORM_PURL)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|rule| !is_legacy_rule(rule))
        .collect();
    let mut legacy_rules = HashMap::new();
    for rule in rules {
        if let Some(id) = rule.get("id").and_then(Value::as_str)
            && is_legacy_rule(rule)
        {
            legacy_rules.insert(id.to_owned(), rule.clone());
        }
    }
    TerraformScan {
        cli_rules,
        by_purl,
        legacy_rules,
        findings: Vec::new(),
        unclassified: Vec::new(),
    }
}

enum LocationKey {
    Line(f64),
    Text(String),
}

fn number_text(number: f64) -> String {
    if number.is_finite() && number.fract() == 0.0 {
        format!("{}", number as i64)
    } else {
        js_number(number)
    }
}

fn terraform_rule_finding(
    rule: &Value,
    path: &str,
    location_key: LocationKey,
    summary: &str,
    evidence_line: Option<f64>,
) -> CoreResult<DetectorFinding> {
    let (line, key_text) = match &location_key {
        LocationKey::Line(line) => (Some(*line), number_text(*line)),
        LocationKey::Text(text) => (evidence_line, text.clone()),
    };
    let numeric_line = line.unwrap_or(1.0);
    let mut finding = rule_finding(rule, path, numeric_line, summary)?;
    let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
    finding.id = format!("{rule_id}:{path}:{key_text}");
    finding.location.line = line;
    Ok(finding)
}

fn legacy_finding(
    rule: &Value,
    path: &str,
    declaration: &TerraformLegacyDeclaration,
    summary: &str,
) -> CoreResult<DetectorFinding> {
    let (line, column) = match declaration {
        TerraformLegacyDeclaration::InterpolationOnly(item) => (item.line, item.column),
        TerraformLegacyDeclaration::LegacyFunction(item) => (item.line, item.column),
    };
    let mut finding = rule_finding(rule, path, line as f64, summary)?;
    let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
    finding.id = format!("{rule_id}:{path}:{line}:{column}");
    finding.location.column = Some(column as f64);
    Ok(finding)
}

fn provider_rules<'a>(scan: &'a TerraformScan, namespace: &str, name: &str) -> &'a [Value] {
    scan.by_purl
        .get(&provider_purl(namespace, name))
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn relative_posix(root: &str, file: &str) -> String {
    crate::port::paths::relative_posix(root, file).unwrap_or_default()
}

fn scan_version_file(
    scan: &mut TerraformScan,
    path: &str,
    name: &str,
    contents: &str,
) -> CoreResult<()> {
    let mut declarations: Vec<(String, f64)> = Vec::new();
    if MISE_FILE_NAMES.contains(name) {
        for pin in parse_mise_pins(contents)? {
            if pin.get("purl").and_then(Value::as_str) != Some(TERRAFORM_PURL) {
                continue;
            }
            let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
            let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            if TERRAFORM_VERSION_RE.is_match(value) {
                declarations.push((value.to_owned(), line));
            } else {
                scan.unclassified
                    .push(no_version_data(path, line, TERRAFORM_PURL, value)?);
            }
        }
    } else if name == ".terraform-version" {
        for declaration in parse_terraform_version_file(contents)? {
            if let Some(value) = declaration.get("value").and_then(Value::as_str) {
                let line = declaration
                    .get("line")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                declarations.push((value.to_owned(), line));
            }
        }
    } else {
        for declaration in parse_tool_versions_terraform(contents)? {
            if let Some(value) = declaration.get("value").and_then(Value::as_str) {
                let line = declaration
                    .get("line")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                declarations.push((value.to_owned(), line));
            }
        }
    }
    for (value, line) in declarations {
        if let Some(rule) = first_matching_rule(&scan.cli_rules, std::slice::from_ref(&value)) {
            let summary = format!(
                "{path} pins Terraform {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            scan.findings.push(terraform_rule_finding(
                &rule,
                path,
                LocationKey::Line(line),
                &summary,
                None,
            )?);
        }
    }
    Ok(())
}

fn scan_lock_file(scan: &mut TerraformScan, path: &str, contents: &str) -> CoreResult<()> {
    for provider in parse_terraform_lock(contents) {
        let parts: Vec<&str> = provider.address.split('/').collect();
        if parts.len() < 3 {
            continue;
        }
        let host = parts[0];
        let namespace = parts[1];
        let provider_name = parts[2];
        if host.to_lowercase() != REGISTRY_HOST || namespace.is_empty() || provider_name.is_empty()
        {
            continue;
        }
        let rules = provider_rules(
            scan,
            &namespace.to_lowercase(),
            &provider_name.to_lowercase(),
        )
        .to_vec();
        if let Some(rule) = first_matching_rule(&rules, std::slice::from_ref(&provider.value)) {
            let summary = format!(
                "{path} locks provider {namespace}/{provider_name} {}. {}",
                provider.value,
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            scan.findings.push(terraform_rule_finding(
                &rule,
                path,
                LocationKey::Line(provider.line as f64),
                &summary,
                None,
            )?);
        }
    }
    Ok(())
}

fn scan_declaration(
    scan: &mut TerraformScan,
    path: &str,
    declaration: &TerraformDeclaration,
) -> CoreResult<()> {
    if declaration.kind == "required_version" {
        if let Some(rule) = rule_for_declared(&scan.cli_rules, &declaration.value) {
            let summary = format!(
                "{path} requires Terraform {}. {}",
                declaration.value,
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            scan.findings.push(terraform_rule_finding(
                &rule,
                path,
                LocationKey::Line(declaration.line as f64),
                &summary,
                None,
            )?);
        }
        return Ok(());
    }
    let local_name = declaration.provider.as_deref().unwrap_or("");
    let Some(source) = provider_source(declaration.source.as_deref(), local_name) else {
        return Ok(());
    };
    let rules = provider_rules(scan, &source.namespace, &source.name).to_vec();
    if let Some(rule) = rule_for_declared(&rules, &declaration.value) {
        let summary = format!(
            "{path} requires provider {}/{} {}. {}",
            source.namespace,
            source.name,
            declaration.value,
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        );
        scan.findings.push(terraform_rule_finding(
            &rule,
            path,
            LocationKey::Line(declaration.line as f64),
            &summary,
            None,
        )?);
    }
    Ok(())
}

fn scan_legacy_form(
    scan: &mut TerraformScan,
    path: &str,
    declaration: &TerraformLegacyDeclaration,
) -> CoreResult<()> {
    match declaration {
        TerraformLegacyDeclaration::InterpolationOnly(item) => {
            if let Some(rule) = scan.legacy_rules.get(INTERPOLATION_RULE_ID) {
                let summary = format!(
                    "{path} uses the interpolation-only string {}. {}",
                    item.value,
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                scan.findings
                    .push(legacy_finding(rule, path, declaration, &summary)?);
            }
        }
        TerraformLegacyDeclaration::LegacyFunction(item) => {
            let Some(rule) = scan.legacy_rules.get(LEGACY_FUNCTION_RULE_ID) else {
                return Ok(());
            };
            let count = item.arguments.len();
            let summary = format!(
                "{path} calls the {}() function with {count} {}. {}",
                item.name,
                if count == 1 { "argument" } else { "arguments" },
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            scan.findings
                .push(legacy_finding(rule, path, declaration, &summary)?);
        }
    }
    Ok(())
}

fn unjudged_reason(value: &str) -> String {
    if UNJUDGED_REFERENCE.is_match(value) {
        "the value is a variable or module reference, so Offing does not judge it".to_owned()
    } else {
        "the value is not one plain version literal, so Offing does not judge it".to_owned()
    }
}

fn managed_kubernetes_purl(product: &str) -> &'static str {
    match product {
        "amazon-eks" => "pkg:generic/amazon-eks",
        "google-kubernetes-engine" => "pkg:generic/google-gke",
        "azure-kubernetes-service" => "pkg:generic/azure-aks",
        _ => "",
    }
}

fn scan_managed_kubernetes(
    scan: &mut TerraformScan,
    path: &str,
    declaration: &ManagedKubernetesDeclaration,
) -> CoreResult<()> {
    let location = SourceLocation {
        path: path.to_owned(),
        line: Some(declaration.line as f64),
        column: None,
        json_pointer: None,
    };
    let Some(product) = declaration.product.as_deref() else {
        scan.unclassified.push(DetectorUnclassifiedReference {
            component: "kubernetes".to_owned(),
            reference: declaration.value.clone(),
            reason: "the module source is not a known managed Kubernetes module".to_owned(),
            location,
        });
        return Ok(());
    };
    if !declaration.literal {
        let reason = unjudged_reason(&declaration.value);
        scan.unclassified.push(DetectorUnclassifiedReference {
            component: product.to_owned(),
            reference: declaration.value.clone(),
            reason,
            location,
        });
        return Ok(());
    }
    let rules = scan
        .by_purl
        .get(&format!("pkg:generic/{product}"))
        .or_else(|| scan.by_purl.get(managed_kubernetes_purl(product)))
        .cloned()
        .unwrap_or_default();
    if let Some(rule) = rule_for_partial_version(&rules, &declaration.value) {
        let target = if declaration.block == "module" {
            format!("module.{}", declaration.name)
        } else {
            format!("{}.{}", declaration.block, declaration.name)
        };
        let summary = format!(
            "{path} sets {target} {} {}. {}",
            declaration.attribute,
            declaration.value,
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        );
        scan.findings.push(terraform_rule_finding(
            &rule,
            path,
            LocationKey::Line(declaration.line as f64),
            &summary,
            None,
        )?);
    } else if !PARTIAL_VERSION.is_match(js_trim(&declaration.value)) {
        scan.unclassified.push(DetectorUnclassifiedReference {
            component: product.to_owned(),
            reference: declaration.value.clone(),
            reason: "the value is not a Kubernetes version number, so Offing does not judge it"
                .to_owned(),
            location,
        });
    }
    Ok(())
}

fn scan_configuration_file(scan: &mut TerraformScan, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_terraform_file(contents) {
        scan_declaration(scan, path, &declaration)?;
    }
    for declaration in parse_terraform_legacy(contents) {
        scan_legacy_form(scan, path, &declaration)?;
    }
    for declaration in parse_managed_kubernetes(contents) {
        scan_managed_kubernetes(scan, path, &declaration)?;
    }
    Ok(())
}

fn engine_purl(engine: &str) -> Option<&'static str> {
    match engine.to_lowercase().as_str() {
        "postgres" | "postgresql" => Some("pkg:generic/postgresql"),
        "mysql" => Some("pkg:generic/mysql"),
        "mariadb" => Some("pkg:generic/mariadb"),
        "redis" => Some("pkg:generic/redis"),
        "mongo" | "mongodb" => Some("pkg:generic/mongodb"),
        _ => None,
    }
}

fn plan_declaration_rule(
    scan: &TerraformScan,
    declaration: &TerraformPlanDeclaration,
) -> Option<Value> {
    match declaration {
        TerraformPlanDeclaration::Cli(item) => rule_for_declared(&scan.cli_rules, &item.value),
        TerraformPlanDeclaration::Provider(item) => {
            let source = provider_source(item.source.as_deref(), &item.provider)?;
            let rules = provider_rules(scan, &source.namespace, &source.name).to_vec();
            rule_for_declared(&rules, &item.value)
        }
        TerraformPlanDeclaration::Engine(item) => {
            let purl = engine_purl(&item.engine)?;
            let key = purl_identity(purl).unwrap_or_else(|_| purl.to_owned());
            let rules = scan.by_purl.get(&key).cloned().unwrap_or_default();
            rule_for_partial_version(&rules, &item.value)
        }
    }
}

fn plan_declaration_summary(
    path: &str,
    declaration: &TerraformPlanDeclaration,
    rule: &Value,
) -> String {
    let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
    match declaration {
        TerraformPlanDeclaration::Cli(item) => format!(
            "{path} ({}) resolves Terraform {}. {rule_summary}",
            item.pointer, item.value
        ),
        TerraformPlanDeclaration::Provider(item) => {
            let source = provider_source(item.source.as_deref(), &item.provider);
            let label = source
                .map(|source| format!("{}/{}", source.namespace, source.name))
                .unwrap_or_else(|| item.provider.clone());
            format!(
                "{path} ({}) constrains provider {label} {}. {rule_summary}",
                item.pointer, item.value
            )
        }
        TerraformPlanDeclaration::Engine(item) => format!(
            "{path} ({}) resolves {}.{} engine {} {}. {rule_summary}",
            item.address, item.resource, item.name, item.engine, item.value
        ),
    }
}

fn scan_plan_declaration(
    scan: &mut TerraformScan,
    path: &str,
    declaration: &TerraformPlanDeclaration,
    line: f64,
) -> CoreResult<()> {
    let Some(rule) = plan_declaration_rule(scan, declaration) else {
        return Ok(());
    };
    let key = match declaration {
        TerraformPlanDeclaration::Engine(item) => item.address.clone(),
        other => other.pointer().to_owned(),
    };
    let summary = plan_declaration_summary(path, declaration, &rule);
    scan.findings.push(terraform_rule_finding(
        &rule,
        path,
        LocationKey::Text(key),
        &summary,
        Some(line),
    )?);
    Ok(())
}

fn compare_findings(left: &DetectorFinding, right: &DetectorFinding) -> std::cmp::Ordering {
    if left.location.path != right.location.path {
        return left
            .location
            .path
            .encode_utf16()
            .cmp(right.location.path.encode_utf16());
    }
    let left_line = left.location.line.unwrap_or(0.0);
    let right_line = right.location.line.unwrap_or(0.0);
    match left_line.partial_cmp(&right_line) {
        Some(std::cmp::Ordering::Equal) | None => locale_compare(&left.id, &right.id),
        Some(ordering) => ordering,
    }
}

/// Analyze a repository with an injected rule set.
pub fn terraform_detector_analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    let files = terraform_files(&context.root);
    if files.tf_files.is_empty() && files.plan_files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let mut scan = create_scan(rules);
    for file in &files.tf_files {
        let Some(contents) = repo_fs::read_text(file) else {
            continue;
        };
        let path = relative_posix(&context.root, file);
        let name = Path::new(file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name == ".terraform-version"
            || name == ".tool-versions"
            || MISE_FILE_NAMES.contains(name.as_str())
        {
            scan_version_file(&mut scan, &path, &name, &contents)?;
        } else if name == ".terraform.lock.hcl" {
            scan_lock_file(&mut scan, &path, &contents)?;
        } else {
            scan_configuration_file(&mut scan, &path, &contents)?;
        }
    }
    for file in &files.plan_files {
        let Some(contents) = repo_fs::read_text(file) else {
            continue;
        };
        let path = relative_posix(&context.root, file);
        let declarations = parse_terraform_plan_json(&contents);
        if declarations.is_empty() {
            continue;
        }
        let lines = json_string_lines(&contents);
        for declaration in &declarations {
            let line = plan_declaration_line(&lines, declaration) as f64;
            scan_plan_declaration(&mut scan, &path, declaration, line)?;
        }
    }
    scan.findings.sort_by(compare_findings);
    Ok(DetectorAnalysis {
        findings: scan.findings,
        unclassified: scan.unclassified,
    })
}

/// Analyze a repository with the active bundled registries.
pub fn terraform_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let terraform = load_data_file("registry/terraform.json")?;
    let database = load_data_file("registry/database.json")?;
    let kubernetes = load_data_file("registry/kubernetes.json")?;
    let managed = [
        "pkg:generic/amazon-eks",
        "pkg:generic/google-gke",
        "pkg:generic/azure-aks",
    ];
    let mut rules = terraform
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    rules.extend(
        database
            .get("rules")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
    );
    rules.extend(
        kubernetes
            .get("rules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|rule| {
                rule.get("purl")
                    .and_then(Value::as_str)
                    .is_some_and(|purl| managed.contains(&purl))
            })
            .cloned(),
    );
    terraform_detector_analyze_with_rules(context, &rules)
}

pub fn terraform_detector_scan_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    Ok(terraform_detector_analyze_with_rules(context, rules)?.findings)
}

pub fn terraform_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(terraform_detector_analyze(context)?.findings)
}

#[derive(Clone, Copy, Debug)]
pub struct TerraformDetector;

impl TerraformDetector {
    pub const ID: &'static str = "terraform";

    pub fn inputs() -> DetectorInputs {
        let mut file_names: Vec<String> =
            vec![".terraform-version".into(), ".tool-versions".into()];
        file_names.extend(MISE_FILES.iter().map(|name| (*name).to_owned()));
        file_names.extend(
            [".terraform.lock.hcl", "*plan*.json", "*.tfplan.json"]
                .iter()
                .map(|name| (*name).to_owned()),
        );
        DetectorInputs {
            file_names: Some(file_names),
            extensions: Some(vec![".tf".into()]),
            directories: None,
            source_extensions: None,
        }
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        terraform_detector_scan(context)
    }

    pub fn analyze(&self, context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
        terraform_detector_analyze(context)
    }
}

pub fn terraform_detector() -> TerraformDetector {
    TerraformDetector
}

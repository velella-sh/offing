//! Port of `src/detectors/kubernetes/index.ts`.

#[path = "repo_fs.rs"]
pub mod repo_fs;
#[path = "yaml.rs"]
pub mod yaml;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

use crate::port::detectors::kubernetes::api_version::rule_version;
use crate::port::detectors::kubernetes::helm_charts::{
    chart_publishers, chart_purl, chart_version, repository_address,
};
use crate::port::detectors::kubernetes::parse_helm::{
    ApiDeclaration as HelmApiDeclaration, ChartDependencyDeclaration, parse_chart, parse_template,
};
use crate::port::detectors::kubernetes::parse_kustomize::{
    KustomizeDeclaration, parse_kustomization,
};
use crate::port::detectors::kubernetes::parse_manifest::parse_manifest;
use crate::port::detectors::kubernetes::parse_releases::{
    ReleaseParseResult, parse_argo, parse_helmfile,
};
use crate::port::ebb_data::load_data_file;
use crate::port::required::CoreResult;
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs,
    DetectorUnclassifiedReference, SourceLocation,
};
use velella_ebb::vers::parse_vers_lenient;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const MAXIMUM_INPUT_BYTES: u64 = 1024 * 1024;
const SKIPPED_DIRECTORIES: &[&str] = &[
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
const CHART_FILE: &str = "Chart.yaml";
const PURL_PREFIX: &str = "pkg:generic/kubernetes/";
const HELM_REPOSITORY_PURL_PREFIX: &str = "pkg:generic/helm-repository/";

static YAML_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.ya?ml$").expect("yaml file regex"));
static KUSTOMIZATION_FILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^kustomization\.ya?ml$|^Kustomization$").expect("kustomization regex")
});
static HELMFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^helmfile\.ya?ml(?:\.gotmpl)?$|(?:^|/)helmfile\.d/[^/]+\.ya?ml(?:\.gotmpl)?$")
        .expect("helmfile regex")
});
static HELM_TEMPLATE_OUTPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^# Source:\s+\S+/templates/\S+").expect("helm template output regex")
});

/// True when the file looks like the stdout of `helm template`.
pub fn looks_like_helm_template_output(contents: &str) -> bool {
    HELM_TEMPLATE_OUTPUT.is_match(contents)
}

/// Map a Chart.yaml `repository` URL to a reviewed repository identity.
pub fn helm_repository_purl(repository: &str) -> Option<String> {
    let host_path = repository_address(repository)?;
    if host_path == "charts.helm.sh/stable"
        || host_path == "kubernetes-charts.storage.googleapis.com"
    {
        return Some(format!("{HELM_REPOSITORY_PURL_PREFIX}stable"));
    }
    if host_path == "charts.helm.sh/incubator"
        || host_path == "kubernetes-charts-incubator.storage.googleapis.com"
    {
        return Some(format!("{HELM_REPOSITORY_PURL_PREFIX}incubator"));
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileKind {
    Manifest,
    Template,
    Kustomization,
    Chart,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub file: String,
    pub kind: FileKind,
}

fn file_candidate(
    directory: &str,
    entry: &repo_fs::DirectoryEntry,
    is_chart: bool,
) -> Option<Candidate> {
    if is_chart && entry.name == "Chart.lock" {
        return None;
    }
    if is_chart && entry.name == CHART_FILE {
        return Some(Candidate {
            file: repo_fs::join_path(directory, &entry.name),
            kind: FileKind::Chart,
        });
    }
    if KUSTOMIZATION_FILE.is_match(&entry.name) {
        return Some(Candidate {
            file: repo_fs::join_path(directory, &entry.name),
            kind: FileKind::Kustomization,
        });
    }
    if YAML_FILE.is_match(&entry.name) || HELMFILE.is_match(&entry.name) {
        return Some(Candidate {
            file: repo_fs::join_path(directory, &entry.name),
            kind: FileKind::Manifest,
        });
    }
    None
}

enum DirectoryAction {
    Skip,
    Templates(String),
    Walk(String),
}

fn directory_action(
    directory: &str,
    entry: &repo_fs::DirectoryEntry,
    is_chart: bool,
) -> DirectoryAction {
    if SKIPPED_DIRECTORIES.contains(&entry.name.as_str()) {
        return DirectoryAction::Skip;
    }
    if is_chart && entry.name == "charts" {
        return DirectoryAction::Skip;
    }
    let path = repo_fs::join_path(directory, &entry.name);
    if is_chart && entry.name == "templates" {
        DirectoryAction::Templates(path)
    } else {
        DirectoryAction::Walk(path)
    }
}

fn collect_templates(directory: &str, depth: usize, files: &mut Vec<Candidate>) {
    if depth > MAXIMUM_DEPTH {
        return;
    }
    for entry in repo_fs::read_entries(directory) {
        if entry.is_file
            && !entry.is_symbolic_link
            && YAML_FILE.is_match(&entry.name)
            && files.len() < MAXIMUM_FILES
        {
            files.push(Candidate {
                file: repo_fs::join_path(directory, &entry.name),
                kind: FileKind::Template,
            });
        }
    }
}

fn walk(directory: &str, depth: usize, files: &mut Vec<Candidate>) {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
        return;
    }
    let entries = repo_fs::read_entries(directory);
    let is_chart = entries
        .iter()
        .any(|entry| entry.is_file && entry.name == CHART_FILE);
    for entry in &entries {
        if entry.is_symbolic_link {
            continue;
        }
        if entry.is_directory {
            match directory_action(directory, entry, is_chart) {
                DirectoryAction::Templates(path) => {
                    collect_templates(&path, depth + 1, files);
                }
                DirectoryAction::Walk(path) => walk(&path, depth + 1, files),
                DirectoryAction::Skip => {}
            }
            continue;
        }
        if !entry.is_file {
            continue;
        }
        if let Some(candidate) = file_candidate(directory, entry, is_chart) {
            files.push(candidate);
        }
    }
}

/// Find candidate files; a chart's `templates/` are Helm templates and its nested `charts/` are skipped.
pub fn candidate_files(root: &str) -> Vec<Candidate> {
    let mut files = Vec::new();
    walk(root, 0, &mut files);
    files
}

#[derive(Clone, Debug)]
struct Located {
    path: String,
    declaration: HelmApiDeclaration,
}

#[derive(Clone, Debug)]
struct LocatedDependency {
    path: String,
    verb: &'static str,
    dependency: ChartDependencyDeclaration,
}

fn releases(path: &str, contents: &str) -> Option<ReleaseParseResult> {
    if HELMFILE.is_match(path) {
        return Some(parse_helmfile(contents));
    }
    if contents.contains("argoproj") {
        return Some(parse_argo(contents));
    }
    None
}

fn api_declarations(kind: FileKind, contents: &str) -> Vec<HelmApiDeclaration> {
    if kind != FileKind::Kustomization && !contents.contains("apiVersion") {
        return Vec::new();
    }
    if kind == FileKind::Kustomization {
        return parse_kustomization(contents)
            .into_iter()
            .filter_map(|entry| match entry {
                KustomizeDeclaration::Api(declaration) => Some(declaration),
                KustomizeDeclaration::Resource(_) => None,
            })
            .collect();
    }
    if kind == FileKind::Template {
        return parse_template(contents);
    }
    if looks_like_helm_template_output(contents) || !contents.contains("{{") {
        parse_manifest(contents)
    } else {
        parse_template(contents)
    }
}

struct Declarations {
    apis: Vec<Located>,
    dependencies: Vec<LocatedDependency>,
    unclassified: Vec<DetectorUnclassifiedReference>,
}

fn relative_posix(root: &str, file: &str) -> String {
    let root = Path::new(root);
    let file_path = Path::new(file);
    if let Ok(relative) = file_path.strip_prefix(root) {
        return relative.to_string_lossy().replace('\\', "/");
    }
    crate::port::paths::relative_posix(&root.to_string_lossy(), file).unwrap_or_default()
}

fn declarations(root: &str) -> CoreResult<Declarations> {
    let mut apis = Vec::new();
    let mut dependencies = Vec::new();
    let mut unclassified = Vec::new();
    for candidate in candidate_files(root) {
        let Candidate { file, kind } = candidate;
        let Some(size) = repo_fs::stat_size(&file) else {
            continue;
        };
        if size > MAXIMUM_INPUT_BYTES {
            continue;
        }
        let Some(contents) = repo_fs::read_text(&file) else {
            continue;
        };
        let path = relative_posix(root, &file);
        let charts = if kind == FileKind::Chart {
            let chart = parse_chart(&contents);
            Some(ReleaseParseResult {
                dependencies: chart.dependencies,
                unclassified: chart.unclassified,
            })
        } else {
            releases(&path, &contents)
        };
        if let Some(charts) = charts {
            let verb = if kind == FileKind::Chart {
                "depends on"
            } else {
                "installs"
            };
            for dependency in charts.dependencies {
                dependencies.push(LocatedDependency {
                    path: path.clone(),
                    verb,
                    dependency,
                });
            }
            for reference in charts.unclassified {
                unclassified.push(DetectorUnclassifiedReference {
                    component: if kind == FileKind::Chart {
                        "helm-chart-dependency".to_owned()
                    } else {
                        "helm-chart-release".to_owned()
                    },
                    reference: reference.value,
                    reason: reference.reason,
                    location: SourceLocation {
                        path: path.clone(),
                        line: Some(reference.line as f64),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
        }
        if kind != FileKind::Chart && !path.ends_with(".gotmpl") {
            for declaration in api_declarations(kind, &contents) {
                apis.push(Located {
                    path: path.clone(),
                    declaration,
                });
            }
        }
    }
    Ok(Declarations {
        apis,
        dependencies,
        unclassified,
    })
}

fn rules_by_purl(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut map: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        map.entry(purl.to_owned()).or_default().push(rule.clone());
    }
    map
}

fn covers_every_version(rule: &Value) -> bool {
    rule.get("vers")
        .and_then(Value::as_str)
        .and_then(|vers| parse_vers_lenient(vers).ok())
        .is_some_and(|range| range.all)
}

fn covers(rule: &Value, version: &str) -> bool {
    rule_covers(rule, version).unwrap_or(false)
}

fn report(
    findings: &mut Vec<DetectorFinding>,
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<()> {
    findings.push(rule_finding(rule, path, line, summary)?);
    Ok(())
}

fn rule_summary(rule: &Value) -> String {
    rule.get("summary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn api_findings(
    apis: &[Located],
    rules: &IndexMap<String, Vec<Value>>,
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for Located { path, declaration } in apis {
        if declaration.group.is_empty() {
            continue;
        }
        let candidates = rules.get(&format!(
            "{PURL_PREFIX}{}/{}",
            declaration.group, declaration.resource
        ));
        let version = rule_version(&declaration.version)?.unwrap_or_default();
        if version.is_empty() {
            continue;
        }
        let Some(candidates) = candidates else {
            continue;
        };
        let Some(rule) = candidates.iter().find(|item| covers(item, &version)) else {
            continue;
        };
        let summary = format!(
            "{path} declares {} {}. {}",
            declaration.value,
            declaration.resource,
            rule_summary(rule)
        );
        report(&mut findings, rule, path, declaration.line as f64, &summary)?;
    }
    Ok(findings)
}

fn dependency_rule(
    dependency: &ChartDependencyDeclaration,
    rules: &IndexMap<String, Vec<Value>>,
    publishers: &IndexMap<String, String>,
) -> Option<Value> {
    let repository = dependency.repository.as_deref()?;
    if repository.is_empty() {
        return None;
    }
    let purl = helm_repository_purl(repository)
        .or_else(|| chart_purl(repository, &dependency.name, publishers));
    let candidates = purl
        .and_then(|purl| rules.get(&purl))
        .cloned()
        .unwrap_or_default();
    let pinned = chart_version(dependency.version.as_deref());
    let matched = pinned.and_then(|pinned| {
        candidates
            .iter()
            .find(|item| covers(item, &pinned))
            .cloned()
    });
    matched.or_else(|| {
        candidates
            .iter()
            .find(|item| covers_every_version(item))
            .cloned()
    })
}

fn dependency_findings(
    dependencies: &[LocatedDependency],
    rules: &IndexMap<String, Vec<Value>>,
    publishers: &IndexMap<String, String>,
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for LocatedDependency {
        path,
        verb,
        dependency,
    } in dependencies
    {
        let Some(rule) = dependency_rule(dependency, rules, publishers) else {
            continue;
        };
        let named = match dependency.version.as_deref() {
            Some(version) if !version.is_empty() => format!("{} {version}", dependency.name),
            _ => dependency.name.clone(),
        };
        let summary = format!(
            "{path} {verb} {named} from {}. {}",
            dependency.repository.as_deref().unwrap_or(""),
            rule_summary(&rule)
        );
        report(&mut findings, &rule, path, dependency.line as f64, &summary)?;
    }
    Ok(findings)
}

/// Analyze a repository with an injected rule set.
pub fn kubernetes_detector_analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    let parsed = declarations(&context.root)?;
    if parsed.apis.is_empty() && parsed.dependencies.is_empty() && parsed.unclassified.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = rules_by_purl(rules);
    let publishers = chart_publishers(rules);
    let mut findings = api_findings(&parsed.apis, &by_purl)?;
    findings.extend(dependency_findings(
        &parsed.dependencies,
        &by_purl,
        &publishers,
    )?);
    Ok(DetectorAnalysis {
        findings,
        unclassified: parsed.unclassified,
    })
}

/// Analyze a repository with the active bundled registries.
pub fn kubernetes_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let kubernetes = load_data_file("registry/kubernetes.json")?;
    let charts = load_data_file("registry/helm-charts.json")?;
    let mut rules = kubernetes
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    rules.extend(
        charts
            .get("rules")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
    );
    kubernetes_detector_analyze_with_rules(context, &rules)
}

pub fn kubernetes_detector_scan_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    Ok(kubernetes_detector_analyze_with_rules(context, rules)?.findings)
}

pub fn kubernetes_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(kubernetes_detector_analyze(context)?.findings)
}

#[derive(Clone, Copy, Debug)]
pub struct KubernetesDetector;

impl KubernetesDetector {
    pub const ID: &'static str = "kubernetes";

    pub fn inputs() -> DetectorInputs {
        DetectorInputs {
            file_names: Some(vec!["Kustomization".into(), "Chart.yaml".into()]),
            extensions: Some(vec![".yaml".into(), ".yml".into(), ".gotmpl".into()]),
            directories: None,
            source_extensions: None,
        }
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        kubernetes_detector_scan(context)
    }

    pub fn analyze(&self, context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
        kubernetes_detector_analyze(context)
    }
}

pub fn kubernetes_detector() -> KubernetesDetector {
    KubernetesDetector
}

//! Port of `src/infra-compat/kubernetes.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use crate::port::detectors::terraform::hcl::{attribute_values, direct_blocks, prepare_hcl};
use crate::port::detectors::terraform::kubernetes::parse_managed_kubernetes;
use crate::port::offing_error::{PortError, PortResult};

use crate::port::compat_check::support::{
    FactExtra, Repository, RepositoryFile, VersionFact, fact, incompatibility,
};
use crate::types::{Incompatibility, IncompatibilityDomain};

const API_SERVER: &str = "pkg:generic/kube-apiserver";
const KUBELET: &str = "pkg:generic/kubelet";

static FULL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v?(\d+\.\d+)(\.\d+)?(?:-[A-Za-z0-9_.]+)?$").expect("full version")
});
static COMPONENT_IMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:registry\.k8s\.io|k8s\.gcr\.io)/(kube-apiserver|kube-controller-manager|kube-scheduler|kube-proxy|kubectl)(?:-(?:amd64|arm64))?:v(\d+\.\d+\.\d+)")
        .expect("component image")
});
static KINDEST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bkindest/node:v(\d+\.\d+\.\d+)").expect("kindest"));
static KUBERNETES_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*kubernetesVersion:\s*["']?v?(\d+\.\d+\.\d+)"#).expect("kubernetesVersion")
});
static BITNAMI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bbitnami/kubectl:(\d+\.\d+(?:\.\d+)?)").expect("bitnami"));
static KUBECTL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"dl\.k8s\.io/release/v(\d+\.\d+\.\d+)/bin/[\w/]+/kubectl\b").expect("kubectl url")
});
static KUBELET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"dl\.k8s\.io/release/v(\d+\.\d+\.\d+)/bin/[\w/]+/kubelet\b").expect("kubelet url")
});
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:#|//)").expect("comment"));
static BLOCK_HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*"([^"\n]+)""#).expect("block header"));
static TF_FILES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.(?:tf|ya?ml|sh)$|Dockerfile|Containerfile|^Makefile$").expect("tf files")
});

fn node_attribute(resource_type: &str) -> Option<&'static str> {
    Some(match resource_type {
        "aws_eks_node_group" => "version",
        "azurerm_kubernetes_cluster_node_pool" => "orchestrator_version",
        "google_container_node_pool" => "version",
        "google_container_cluster" => "node_version",
        _ => return None,
    })
}

fn ebb_error(error: velella_ebb::errors::EbbError) -> PortError {
    PortError::named("EbbError", error.code.as_str(), error.message)
}

/// ```typescript
/// full(version: string): string | undefined
/// ```
pub fn full(version: &str) -> Option<String> {
    let captures = FULL.captures(crate::port::required::js_trim(version))?;
    let base = captures.get(1)?.as_str();
    let patch = captures
        .get(2)
        .map(|capture| capture.as_str())
        .unwrap_or(".0");
    Some(format!("{base}{patch}"))
}

fn add_fact(
    found: &mut Vec<VersionFact>,
    file: &RepositoryFile,
    purl: &str,
    value: &str,
    line: f64,
) {
    if let Some(version) = full(value) {
        found.push(fact(file, purl, &version, line, FactExtra::default()));
    }
}

/// ```typescript
/// textFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn text_facts(file: &RepositoryFile) -> Vec<VersionFact> {
    let mut found = Vec::new();
    for (index, text) in file.contents.split('\n').enumerate() {
        let text = text.strip_suffix('\r').unwrap_or(text);
        if COMMENT.is_match(text) || text.encode_utf16().count() > 4096 {
            continue;
        }
        let line = (index + 1) as f64;
        for captures in COMPONENT_IMAGE.captures_iter(text) {
            if let (Some(component), Some(version)) = (captures.get(1), captures.get(2)) {
                add_fact(
                    &mut found,
                    file,
                    &format!("pkg:generic/{}", component.as_str()),
                    version.as_str(),
                    line,
                );
            }
        }
        for captures in KINDEST.captures_iter(text) {
            if let Some(version) = captures.get(1) {
                add_fact(&mut found, file, API_SERVER, version.as_str(), line);
            }
        }
        for captures in KUBERNETES_VERSION.captures_iter(text) {
            if let Some(version) = captures.get(1) {
                add_fact(&mut found, file, API_SERVER, version.as_str(), line);
            }
        }
        for captures in BITNAMI.captures_iter(text) {
            if let Some(version) = captures.get(1) {
                add_fact(
                    &mut found,
                    file,
                    "pkg:generic/kubectl",
                    version.as_str(),
                    line,
                );
            }
        }
        for captures in KUBECTL_URL.captures_iter(text) {
            if let Some(version) = captures.get(1) {
                add_fact(
                    &mut found,
                    file,
                    "pkg:generic/kubectl",
                    version.as_str(),
                    line,
                );
            }
        }
        for captures in KUBELET_URL.captures_iter(text) {
            if let Some(version) = captures.get(1) {
                add_fact(&mut found, file, KUBELET, version.as_str(), line);
            }
        }
    }
    found
}

fn terraform_add(
    found: &mut Vec<VersionFact>,
    file: &RepositoryFile,
    purl: &str,
    value: &str,
    line: f64,
) {
    if let Some(version) = full(value) {
        found.push(fact(file, purl, &version, line, FactExtra::default()));
    }
}

/// ```typescript
/// terraformFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn terraform_facts(file: &RepositoryFile) -> Vec<VersionFact> {
    let mut facts = Vec::new();
    for declaration in parse_managed_kubernetes(&file.contents) {
        if declaration.literal && declaration.product.is_some() {
            terraform_add(
                &mut facts,
                file,
                API_SERVER,
                &declaration.value,
                declaration.line as f64,
            );
        }
    }
    let hcl = prepare_hcl(&file.contents);
    let Some(hcl) = hcl else {
        return facts;
    };
    for block in direct_blocks(&hcl, 0, hcl.source.len()) {
        let resource_type = BLOCK_HEADER
            .captures(&block.header)
            .and_then(|captures| captures.get(1))
            .map(|capture| capture.as_str().to_owned());
        let attribute = if block.name == "resource" {
            resource_type.as_deref().and_then(node_attribute)
        } else {
            None
        };
        let Some(attribute) = attribute else {
            continue;
        };
        for value in attribute_values(&hcl, block.body_start, block.body_end) {
            if value.name == attribute && value.literal {
                terraform_add(&mut facts, file, KUBELET, &value.value, value.line as f64);
            }
        }
    }
    facts
}

/// ```typescript
/// kubernetesFacts(repository: Repository): Promise<VersionFact[]>
/// ```
pub fn kubernetes_facts(repository: &Repository) -> PortResult<Vec<VersionFact>> {
    let files = repository.read(&|name, _| TF_FILES.is_match(name))?;
    let mut facts = Vec::new();
    for file in files {
        if file.path.ends_with(".tf") {
            facts.extend(terraform_facts(&file));
        } else {
            facts.extend(text_facts(&file));
        }
    }
    Ok(facts)
}

/// ```typescript
/// controlPlanesFor(component: VersionFact, servers: readonly VersionFact[]): VersionFact[]
/// ```
pub fn control_planes_for(component: &VersionFact, servers: &[VersionFact]) -> Vec<VersionFact> {
    let own: Vec<VersionFact> = servers
        .iter()
        .filter(|server| server.workspace == component.workspace)
        .cloned()
        .collect();
    if !own.is_empty() {
        return own;
    }
    let unique: HashSet<&str> = servers
        .iter()
        .map(|server| server.version.as_str())
        .collect();
    if unique.len() == 1 {
        servers.iter().take(1).cloned().collect()
    } else {
        Vec::new()
    }
}

/// ```typescript
/// evaluateKubernetes(repository: Repository): Promise<Incompatibility[]>
/// ```
pub fn evaluate_kubernetes(repository: &Repository) -> PortResult<Vec<Incompatibility>> {
    let facts = kubernetes_facts(repository)?;
    let servers: Vec<VersionFact> = facts
        .iter()
        .filter(|fact| fact.purl == API_SERVER)
        .cloned()
        .collect();
    let mut found = Vec::new();
    for component in &facts {
        if component.purl == API_SERVER {
            continue;
        }
        for server in control_planes_for(component, &servers) {
            let query = json!({
                "apiServers": [server.version],
                "components": [{ "purl": component.purl, "version": component.version }],
            });
            let result = velella_ebb::compat::supports_query(&query).map_err(ebb_error)?;
            let source = result
                .get("candidates")
                .and_then(Value::as_array)
                .and_then(|candidates| {
                    candidates
                        .iter()
                        .find(|candidate| {
                            candidate.get("status").and_then(Value::as_str) == Some("not-supported")
                        })
                        .and_then(|candidate| candidate.get("source"))
                })
                .cloned();
            let vers = result
                .get("intersections")
                .and_then(Value::as_array)
                .and_then(|intersections| {
                    intersections
                        .iter()
                        .find(|entry| {
                            entry.get("status").and_then(Value::as_str) == Some("mismatched")
                        })
                        .and_then(|entry| entry.get("vers"))
                        .and_then(Value::as_str)
                })
                .map(str::to_owned);
            if result.get("status").and_then(Value::as_str) != Some("not-supported") {
                continue;
            }
            let (Some(source), Some(vers)) = (source, vers) else {
                continue;
            };
            found.push(incompatibility(
                IncompatibilityDomain::Kubernetes,
                component,
                &server,
                &vers,
                &source,
            ));
        }
    }
    Ok(found)
}

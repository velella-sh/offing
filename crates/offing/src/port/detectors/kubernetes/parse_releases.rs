//! Port of `src/detectors/kubernetes/parse-releases.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::port::detectors::github_actions_matrix::Node;
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::detectors::kubernetes::parse_helm::{
    ChartDependencyDeclaration, ChartUnclassifiedReference, MAXIMUM_DEPENDENCIES,
    MAXIMUM_DOCUMENTS, ScalarField, scalar_field, templated_field,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseParseResult {
    pub dependencies: Vec<ChartDependencyDeclaration>,
    pub unclassified: Vec<ChartUnclassifiedReference>,
}

impl ReleaseParseResult {
    pub fn empty() -> Self {
        Self {
            dependencies: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

fn field(node: Option<&Node>) -> Option<ScalarField> {
    let node = node?;
    if yaml::is_alias_scalar(node) {
        return None;
    }
    scalar_field(Some(node))
}

fn add(
    result: &mut ReleaseParseResult,
    chart: Option<ScalarField>,
    version: Option<ScalarField>,
    repository: Option<ScalarField>,
) {
    if result.dependencies.len() + result.unclassified.len() >= MAXIMUM_DEPENDENCIES {
        return;
    }
    let Some(chart) = chart else {
        return;
    };
    if let Some(templated) =
        templated_field(&[Some(chart.clone()), version.clone(), repository.clone()])
    {
        result.unclassified.push(ChartUnclassifiedReference {
            value: templated.value,
            line: templated.line,
            reason: "the field is a template action, which Offing does not evaluate".to_owned(),
        });
        return;
    }
    result.dependencies.push(ChartDependencyDeclaration {
        kind: "dependency".to_owned(),
        name: chart.value,
        version: version.map(|value| value.value),
        repository: repository.map(|value| value.value),
        line: chart.line,
    });
}

fn maps(node: Option<&Node>) -> Vec<Node> {
    let Some(node) = node else {
        return Vec::new();
    };
    if node.is_map() {
        return vec![node.clone()];
    }
    node.seq_items()
        .map(|items| items.iter().filter(|item| item.is_map()).cloned().collect())
        .unwrap_or_default()
}

fn child<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    if node.is_map() {
        yaml::map_get_node(node, key)
    } else {
        None
    }
}

struct Documents {
    roots: Vec<Node>,
    broken: bool,
}

fn documents(contents: &str) -> Documents {
    let parsed = yaml::parse_all(contents);
    let mut roots = Vec::new();
    let mut broken = false;
    for (index, document) in parsed.into_iter().enumerate() {
        if index >= MAXIMUM_DOCUMENTS {
            break;
        }
        match document {
            Ok(document) => roots.extend(maps(Some(&document.contents))),
            Err(()) => broken = true,
        }
    }
    Documents { roots, broken }
}

fn argo_sources(root: &Node) -> Vec<Node> {
    let api_version = match field(yaml::map_get_node(root, "apiVersion")) {
        Some(value) => value.value,
        None => return Vec::new(),
    };
    if !api_version.starts_with("argoproj.io/") {
        return Vec::new();
    }
    let kind = match field(yaml::map_get_node(root, "kind")) {
        Some(value) => value.value,
        None => return Vec::new(),
    };
    if kind != "Application" && kind != "ApplicationSet" {
        return Vec::new();
    }
    let spec = yaml::map_get_node(root, "spec");
    let source = if kind == "Application" {
        spec
    } else {
        let template = spec.and_then(|node| child(node, "template"));
        template.and_then(|node| child(node, "spec"))
    };
    let Some(source) = source else {
        return Vec::new();
    };
    let mut sources = maps(child(source, "source"));
    sources.extend(maps(child(source, "sources")));
    sources
}

/// Charts that Argo CD installs from a Helm repository.
pub fn parse_argo(contents: &str) -> ReleaseParseResult {
    let mut result = ReleaseParseResult::empty();
    for root in documents(contents).roots {
        for source in argo_sources(&root) {
            add(
                &mut result,
                field(child(&source, "chart")),
                field(child(&source, "targetRevision")),
                field(child(&source, "repoURL")),
            );
        }
    }
    result
}

fn repositories(roots: &[Node]) -> HashMap<String, ScalarField> {
    let mut found = HashMap::new();
    for root in roots {
        for entry in maps(yaml::map_get_node(root, "repositories")) {
            let name = field(child(&entry, "name"));
            let url = field(child(&entry, "url"));
            if let (Some(name), Some(url)) = (name, url) {
                found.insert(name.value, url);
            }
        }
    }
    found
}

static HELMFILE_CHART: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^./:][^/:]*)/([^/]+)$").expect("helmfile chart regex"));

/// Charts that helmfile installs as `<repository name>/<chart>`.
pub fn parse_helmfile(contents: &str) -> ReleaseParseResult {
    let mut result = ReleaseParseResult::empty();
    let parsed = documents(contents);
    if parsed.broken && contents.contains("{{") {
        result.unclassified.push(ChartUnclassifiedReference {
            value: "helmfile".to_owned(),
            line: 1,
            reason: "part of the file is a template that Offing does not evaluate".to_owned(),
        });
    }
    let declared = repositories(&parsed.roots);
    for root in &parsed.roots {
        for release in maps(yaml::map_get_node(root, "releases")) {
            let chart = field(child(&release, "chart"));
            let mut alias = None;
            let mut name = None;
            if let Some(chart) = &chart
                && let Some(captures) = HELMFILE_CHART.captures(&chart.value)
            {
                alias = captures.get(1).map(|group| group.as_str().to_owned());
                name = captures.get(2).map(|group| group.as_str().to_owned());
            }
            let repository = alias.as_deref().and_then(|alias| declared.get(alias));
            let (Some(chart), Some(name), Some(repository)) = (chart, name, repository) else {
                continue;
            };
            add(
                &mut result,
                Some(ScalarField {
                    value: name,
                    line: chart.line,
                }),
                field(child(&release, "version")),
                Some(repository.clone()),
            );
        }
    }
    result
}

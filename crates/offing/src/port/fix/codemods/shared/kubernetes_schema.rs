//! Port of `src/fix/codemods/shared/kubernetes-schema.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::port::detectors::kubernetes::parse_manifest::{MAXIMUM_DOCUMENTS, MAXIMUM_INPUT_BYTES};
use crate::port::fix::codemods::shared::edits::{Edit, slice_utf16, utf16_len, utf16_offset};
use crate::port::fix::codemods::shared::yaml::{self, Document, LineCounter, Node, NodeKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuralApi {
    pub kind: String,
    pub from: String,
    pub to: String,
}

const WORKLOADS: [&str; 4] = ["Deployment", "DaemonSet", "ReplicaSet", "StatefulSet"];
const APPS_BETA: [&str; 3] = ["extensions/v1beta1", "apps/v1beta1", "apps/v1beta2"];

pub fn structural_api(from: &str, kind: &str) -> Option<StructuralApi> {
    if WORKLOADS.contains(&kind) && APPS_BETA.contains(&from) {
        return Some(StructuralApi {
            kind: kind.to_owned(),
            from: from.to_owned(),
            to: "apps/v1".to_owned(),
        });
    }
    if kind == "HorizontalPodAutoscaler" && HPA_BETA.is_match(from) {
        return Some(StructuralApi {
            kind: kind.to_owned(),
            from: from.to_owned(),
            to: "autoscaling/v2".to_owned(),
        });
    }
    if kind == "PodDisruptionBudget" && from == "policy/v1beta1" {
        return Some(StructuralApi {
            kind: kind.to_owned(),
            from: from.to_owned(),
            to: "policy/v1".to_owned(),
        });
    }
    None
}

static HPA_BETA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^autoscaling/v2beta[12]$").unwrap());
static METRIC_RAW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(?:[0-9]+|[0-9]+(?:\.[0-9]+)?[a-zA-Z]+|"[^"\r\n]+"|'[^'\r\n]+')$"#).unwrap()
});
static DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9]+$").unwrap());

#[derive(Clone, Debug)]
struct Resource {
    map: Node,
    anchored: bool,
}

#[derive(Clone, Debug)]
pub struct Manifest {
    text: String,
    lines: LineCounter,
    resources: HashMap<usize, Resource>,
}

fn collect(
    resources: &mut HashMap<usize, Resource>,
    lines: &LineCounter,
    map: &Node,
    anchored: bool,
    depth: usize,
) {
    if depth > 10 {
        return;
    }
    if let Some(version) = map.map_get("apiVersion")
        && version.is_scalar()
    {
        let line = lines.line_pos(version.range.0).0;
        resources.insert(
            line,
            Resource {
                map: map.clone(),
                anchored,
            },
        );
    }
    let is_list = map.map_get("kind").and_then(Node::scalar_string) == Some("List");
    if is_list && let Some(items) = map.map_get("items").and_then(Node::seq_items) {
        for item in items {
            if item.is_map() {
                collect(resources, lines, item, anchored, depth + 1);
            }
        }
    }
}

pub fn read_manifest(text: &str) -> Manifest {
    let lines = LineCounter::new(text);
    let mut resources = HashMap::new();
    if text.len() > MAXIMUM_INPUT_BYTES {
        return Manifest {
            text: text.to_owned(),
            lines,
            resources,
        };
    }
    let documents = yaml::parse_all_documents(text);
    if documents.len() > MAXIMUM_DOCUMENTS || documents.iter().any(|document| document.errors) {
        return Manifest {
            text: text.to_owned(),
            lines,
            resources,
        };
    }
    for document in &documents {
        let Some(contents) = &document.contents else {
            continue;
        };
        if !contents.is_map() {
            continue;
        }
        let anchored = document_anchored(document, contents);
        collect(&mut resources, &lines, contents, anchored, 0);
    }
    Manifest {
        text: text.to_owned(),
        lines,
        resources,
    }
}

fn document_anchored(document: &Document, contents: &Node) -> bool {
    if document.has_anchors() || document.has_aliases() {
        return true;
    }
    fn visit(node: &Node) -> bool {
        if node.anchor.is_some() {
            return true;
        }
        match &node.kind {
            NodeKind::Scalar(_) => false,
            NodeKind::Alias(_) => true,
            NodeKind::Map(entries) => entries
                .iter()
                .any(|pair| visit(&pair.key) || visit(&pair.value)),
            NodeKind::Seq(items) => items.iter().any(visit),
        }
    }
    visit(contents)
}

pub fn structural_edits(
    manifest: &Manifest,
    line: usize,
    api: &StructuralApi,
) -> Result<Vec<Edit>, String> {
    let Some(resource) = manifest.resources.get(&line) else {
        return Err(
            "The Kubernetes resource at the finding no longer matches the parsed API version and kind."
                .to_owned(),
        );
    };
    if resource.map.map_get("kind").and_then(Node::scalar_string) != Some(api.kind.as_str())
        || resource
            .map
            .map_get("apiVersion")
            .and_then(Node::scalar_string)
            != Some(api.from.as_str())
    {
        return Err(
            "The Kubernetes resource at the finding no longer matches the parsed API version and kind."
                .to_owned(),
        );
    }
    if resource.anchored {
        return Err("The Kubernetes resource uses a YAML anchor or alias.".to_owned());
    }
    let Some(spec) = resource.map.map_get("spec") else {
        return Err("The Kubernetes resource does not declare a literal spec mapping.".to_owned());
    };
    if !spec.is_map() {
        return Err("The Kubernetes resource does not declare a literal spec mapping.".to_owned());
    }
    match api.kind.as_str() {
        "PodDisruptionBudget" => disruption_budget_edits(spec),
        "HorizontalPodAutoscaler" => autoscaler_edits(manifest, spec, &api.from),
        kind => workload_edits(manifest, spec, kind),
    }
}

fn non_empty_selector(selector: Option<&Node>) -> bool {
    let Some(selector) = selector else {
        return false;
    };
    if !selector.is_map() {
        return false;
    }
    let labels = selector
        .map_get("matchLabels")
        .is_some_and(|node| node.is_map() && !node.map_entries().unwrap_or(&[]).is_empty());
    let expressions = selector
        .map_get("matchExpressions")
        .is_some_and(|node| node.is_seq() && !node.seq_items().unwrap_or(&[]).is_empty());
    labels || expressions
}

fn disruption_budget_edits(spec: &Node) -> Result<Vec<Edit>, String> {
    if !spec.map_has("selector") || non_empty_selector(spec.map_get("selector")) {
        return Ok(Vec::new());
    }
    Err(
        "An empty or ambiguous PodDisruptionBudget selector can select every pod in policy/v1. Review the migration packet."
            .to_owned(),
    )
}

fn workload_edits(manifest: &Manifest, spec: &Node, kind: &str) -> Result<Vec<Edit>, String> {
    if spec.map_has("rollbackTo") || spec.map_has("templateGeneration") {
        return Err(
            "The workload contains fields removed from apps/v1. Review the migration packet."
                .to_owned(),
        );
    }
    if spec.map_has("selector") {
        return if non_empty_selector(spec.map_get("selector")) {
            Ok(Vec::new())
        } else {
            Err("The workload selector is empty or ambiguous.".to_owned())
        };
    }
    let labels = spec
        .map_get("template")
        .filter(|node| node.is_map())
        .and_then(|template| template.map_get("metadata"))
        .filter(|node| node.is_map())
        .and_then(|metadata| metadata.map_get("labels"));
    let labels = match labels {
        Some(node) if node.is_map() => node,
        _ => {
            return Err(format!(
                "The {kind} pod template labels are not a plain, non-empty string map."
            ));
        }
    };
    let entries = labels.map_entries().unwrap_or(&[]);
    if entries.is_empty()
        || entries
            .iter()
            .any(|pair| pair.key.scalar_string().is_none() || pair.value.scalar_string().is_none())
    {
        return Err(format!(
            "The {kind} pod template labels are not a plain, non-empty string map."
        ));
    }
    let first = spec
        .map_entries()
        .and_then(|items| items.first())
        .map(|pair| &pair.key);
    let Some(first) = first else {
        return Err("The workload spec is not a block mapping.".to_owned());
    };
    if !first.is_scalar() || spec.flow {
        return Err("The workload spec is not a block mapping.".to_owned());
    }
    let label_values: Vec<(String, String)> = entries
        .iter()
        .filter_map(|pair| {
            Some((
                pair.key.scalar_string()?.to_owned(),
                pair.value.scalar_string()?.to_owned(),
            ))
        })
        .collect();
    let offset = first.range.0;
    let (_, col) = manifest.lines.line_pos(offset);
    let indent = " ".repeat(col.saturating_sub(1));
    let eol = if manifest.text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let addition = stringify_selector(&label_values)
        .split('\n')
        .collect::<Vec<_>>()
        .join(&format!("{eol}{indent}"));
    Ok(vec![Edit::new(offset, offset, addition)])
}

fn array_index(key: &str) -> Option<u64> {
    if key.is_empty() || (key.len() > 1 && key.starts_with('0')) {
        return None;
    }
    if !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value = key.parse::<u32>().ok()? as u64;
    (value <= 4_294_967_294).then_some(value)
}

fn object_entries(labels: &[(String, String)]) -> Vec<(String, String)> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for (key, value) in labels {
        if let Some(existing) = entries.iter_mut().find(|(name, _)| name == key) {
            existing.1 = value.clone();
        } else {
            entries.push((key.clone(), value.clone()));
        }
    }
    let mut indexed: Vec<(u64, (String, String))> = Vec::new();
    let mut rest: Vec<(String, String)> = Vec::new();
    for entry in entries {
        match array_index(&entry.0) {
            Some(index) => indexed.push((index, entry)),
            None => rest.push(entry),
        }
    }
    indexed.sort_by_key(|(index, _)| *index);
    indexed
        .into_iter()
        .map(|(_, entry)| entry)
        .chain(rest)
        .collect()
}

fn stringify_selector(labels: &[(String, String)]) -> String {
    let mut lines = vec!["selector:".to_owned(), "  matchLabels:".to_owned()];
    for (key, value) in object_entries(labels) {
        let key = &key;
        let value = &value;
        let rendered_key = crate::port::fix::codemods::shared::yaml_stringify::stringify_string(
            key, true, false, "      ", None,
        );
        let rendered_value = crate::port::fix::codemods::shared::yaml_stringify::stringify_string(
            value,
            false,
            false,
            "      ",
            Some(rendered_key.encode_utf16().count() + 2),
        );
        let separator = if rendered_value.is_empty() || rendered_value.starts_with('\n') {
            ""
        } else {
            " "
        };
        lines.push(format!("    {rendered_key}:{separator}{rendered_value}"));
    }
    format!("{}\n", lines.join("\n"))
}

fn resource_metric(metric: &Node) -> Option<&Node> {
    if !metric.is_map() {
        return None;
    }
    let kind = metric.map_get("type").and_then(Node::scalar_string);
    let key = match kind {
        Some("Resource") => "resource",
        Some("ContainerResource") => "containerResource",
        _ => return None,
    };
    let resource = metric.map_get(key)?;
    resource.is_map().then_some(resource)
}

fn target_pair(resource: &Node, field: Option<&str>) -> Option<(usize, (usize, usize))> {
    let field = field?;
    let entries = resource.map_entries()?;
    let pair = entries.iter().find(|pair| {
        pair.key
            .scalar()
            .is_some_and(|scalar| scalar.value.as_str() == Some(field))
    })?;
    if !pair.key.is_scalar() || !pair.value.is_scalar() {
        return None;
    }
    Some((pair.key.range.0, (pair.value.range.0, pair.value.range.1)))
}

fn metric_target_edit(
    manifest: &Manifest,
    start: usize,
    value: (usize, usize),
    target: (&str, &str),
) -> Option<Edit> {
    let (value_start, end) = value;
    let (line, col) = manifest.lines.line_pos(start);
    if manifest.lines.line_pos(end).0 != line {
        return None;
    }
    let raw = slice_utf16(&manifest.text, value_start, end);
    if !METRIC_RAW.is_match(&raw) {
        return None;
    }
    if target.0 == "Utilization" && !DIGITS.is_match(&raw) {
        return None;
    }
    let indent = " ".repeat(col + 1);
    let eol = if manifest.text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    Some(Edit::new(
        start,
        end,
        format!(
            "target:{eol}{indent}type: {}{eol}{indent}{}: {raw}",
            target.0, target.1
        ),
    ))
}

fn autoscaler_metric_edit(manifest: &Manifest, metric: &Node) -> Result<Edit, String> {
    let unsupported = "The v2beta1 metric requires a custom or ambiguous target migration. Review the migration packet.";
    let Some(resource) = resource_metric(metric) else {
        return Err(unsupported.to_owned());
    };
    if resource.flow || resource.map_has("target") {
        return Err(unsupported.to_owned());
    }
    let fields = [
        (
            "targetAverageUtilization",
            ("Utilization", "averageUtilization"),
        ),
        ("targetAverageValue", ("AverageValue", "averageValue")),
    ];
    let targets: Vec<(&str, (&str, &str))> = fields
        .iter()
        .copied()
        .filter(|(field, _)| resource.map_has(field))
        .collect();
    let field = if targets.len() == 1 {
        Some(targets[0].0)
    } else {
        None
    };
    let pair = target_pair(resource, field);
    let (Some(pair), Some(target)) = (pair, targets.first().map(|(_, target)| *target)) else {
        return Err(unsupported.to_owned());
    };
    metric_target_edit(manifest, pair.0, pair.1, target).ok_or_else(|| unsupported.to_owned())
}

fn autoscaler_edits(manifest: &Manifest, spec: &Node, from: &str) -> Result<Vec<Edit>, String> {
    if from == "autoscaling/v2beta2" || !spec.map_has("metrics") {
        return Ok(Vec::new());
    }
    let Some(metrics) = spec.map_get("metrics") else {
        return Ok(Vec::new());
    };
    if !metrics.is_seq() {
        return Err("The HorizontalPodAutoscaler metrics are not a literal list.".to_owned());
    }
    let mut edits = Vec::new();
    for metric in metrics.seq_items().unwrap_or(&[]) {
        edits.push(autoscaler_metric_edit(manifest, metric)?);
    }
    Ok(edits)
}

#[allow(dead_code)]
fn unused_utf16(text: &str) -> usize {
    utf16_len(text) + utf16_offset(text, 0)
}

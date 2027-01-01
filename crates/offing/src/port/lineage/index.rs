//! Port of `src/lineage/index.ts`.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::port::detectors::container::image_lifecycle::{
    ImageReference, ImageRules, image_lifecycle, image_reference, is_official_application_image,
    lifecycle_matches, load_image_rules,
};
use crate::port::detectors::container::parse_dockerfile::DockerfileCopy;
use crate::port::detectors::container::parse_image::is_interpolated;
use crate::port::lifecycle_event::report_lifecycle_event;
use crate::port::lineage::inputs::{
    ImageBuild, LineageDocument, LineageInputs, read_lineage_inputs,
};
use crate::port::required::{CoreResult, JsError, js_string};

const MAXIMUM_LINKS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Producer {
    pub path: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineageLink {
    pub reference: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_reference: Option<String>,
    pub path: String,
    pub line: usize,
    pub stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    pub parents: Vec<usize>,
    pub relationship: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_os: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matching_tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_lookup_incomplete: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub producer: Option<Producer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageChain {
    pub image: String,
    pub path: String,
    pub line: usize,
    pub stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub links: Vec<LineageLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestTags {
    pub tags: Vec<String>,
    pub complete: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageLineage {
    pub schema_version: String,
    pub chains: Vec<ImageChain>,
}

#[derive(Clone, Debug)]
struct BuildTarget {
    inputs: LineageInputs,
    document: LineageDocument,
    index: usize,
    build: Option<ImageBuild>,
}

struct GraphContext {
    rules: ImageRules,
    producers: HashMap<String, Vec<BuildTarget>>,
    targets: HashMap<String, Vec<BuildTarget>>,
    digest_tags: HashMap<String, DigestTags>,
}

#[derive(Clone, Debug)]
struct LinkOrigin {
    reference: String,
    path: String,
    line: usize,
    stage: Option<String>,
    relationship: String,
    repository: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct Classified {
    status: String,
    rule_id: Option<String>,
    deadline: Option<String>,
    reason: Option<String>,
}

pub fn name_with_tag(image: &ImageReference) -> String {
    format!(
        "{}/{}:{}",
        image.registry,
        image.repository,
        image.tag.as_deref().unwrap_or("latest")
    )
}

pub fn digest_key(image: &ImageReference) -> String {
    format!(
        "{}/{}@{}",
        image.registry,
        image.repository,
        image.digest.as_deref().unwrap_or("undefined")
    )
}

fn document_key(inputs: &LineageInputs, document: &LineageDocument) -> String {
    let host = inputs
        .repository
        .as_ref()
        .map(|repository| Value::String(repository.host.clone()))
        .unwrap_or(Value::Null);
    let name = inputs
        .repository
        .as_ref()
        .map(|repository| Value::String(repository.name.clone()))
        .unwrap_or(Value::Null);
    serde_json::to_string(&Value::Array(vec![
        host,
        name,
        Value::String(document.path.clone()),
    ]))
    .unwrap_or_default()
}

fn target_key(target: &BuildTarget) -> String {
    format!(
        "{}:{}",
        document_key(&target.inputs, &target.document),
        target.index
    )
}

fn published_targets(inputs: &LineageInputs) -> Vec<BuildTarget> {
    let documents: HashMap<&str, &LineageDocument> = inputs
        .documents
        .iter()
        .map(|document| (document.path.as_str(), document))
        .collect();
    let mut result = Vec::new();
    for build in &inputs.builds {
        let Some(document) = documents.get(build.path.as_str()).copied() else {
            continue;
        };
        if let Some(repository) = &inputs.repository
            && let Some(source) = &build.evidence.source
            && source != &format!("{}/{}", repository.host, repository.name)
        {
            continue;
        }
        result.push(BuildTarget {
            inputs: inputs.clone(),
            document: document.clone(),
            index: build.stage,
            build: Some(build.clone()),
        });
    }
    result
}

fn repository_of(inputs: &LineageInputs) -> Option<String> {
    inputs
        .repository
        .as_ref()
        .map(|repository| repository.name.clone())
}

fn producer_for(
    producers: &HashMap<String, Vec<BuildTarget>>,
    image: &ImageReference,
) -> Option<BuildTarget> {
    if image.tag.is_none() || image.tag.as_deref() == Some("latest") {
        return None;
    }
    let matches = producers.get(&name_with_tag(image))?;
    let first = matches.first()?;
    let first_key = target_key(first);
    if matches.iter().all(|entry| target_key(entry) == first_key) {
        Some(first.clone())
    } else {
        None
    }
}

fn index_target(context: &mut GraphContext, target: &BuildTarget) {
    let Some(build) = &target.build else {
        return;
    };
    let Some(image) = image_reference(&build.reference) else {
        return;
    };
    context
        .producers
        .entry(name_with_tag(&image))
        .or_default()
        .push(target.clone());
    context
        .targets
        .entry(document_key(&target.inputs, &target.document))
        .or_default()
        .push(target.clone());
}

fn classify(image: &ImageReference, context: &GraphContext) -> CoreResult<Classified> {
    let lifecycle = image_lifecycle(image, &context.rules)?;
    let rule = lifecycle_matches(&lifecycle)
        .first()
        .map(|entry| entry.rule.clone());
    if let Some(rule) = rule {
        let event = rule.get("event").cloned().unwrap_or(Value::Null);
        let status = match report_lifecycle_event(&event)? {
            Value::String(text) => text,
            other => js_string(Some(&other)),
        };
        return Ok(Classified {
            status,
            rule_id: rule.get("id").and_then(Value::as_str).map(str::to_owned),
            deadline: rule
                .get("deadline")
                .and_then(Value::as_str)
                .map(str::to_owned),
            reason: None,
        });
    }
    if let Some(reason) = lifecycle.reason {
        return Ok(Classified {
            status: "unknown".into(),
            rule_id: None,
            deadline: None,
            reason: Some(reason),
        });
    }
    if image.tag.is_none() || image.tag.as_deref() == Some("latest") {
        return Ok(Classified {
            status: "unknown".into(),
            rule_id: None,
            deadline: None,
            reason: Some("The image does not name a release tag.".into()),
        });
    }
    Ok(Classified {
        status: "no-data".into(),
        rule_id: None,
        deadline: None,
        reason: Some("No reviewed lifecycle rule covers this release line.".into()),
    })
}

fn classify_unresolved(value: &str) -> Classified {
    Classified {
        status: "unknown".into(),
        rule_id: None,
        deadline: None,
        reason: Some(if is_interpolated(value).unwrap_or(false) {
            "A build argument or variable has no usable literal default.".into()
        } else {
            "The reference does not name a recognized image.".into()
        }),
    }
}

fn apply_classified(link: &mut LineageLink, classified: Classified) {
    link.status = classified.status;
    link.rule_id = classified.rule_id;
    link.deadline = classified.deadline;
    link.reason = classified.reason;
}

fn digest_link(
    mut link: LineageLink,
    image: &ImageReference,
    context: &GraphContext,
) -> CoreResult<(LineageLink, Option<ImageReference>)> {
    let found = context.digest_tags.get(&digest_key(image));
    let tags: Vec<String> = found.map(|tags| tags.tags.clone()).unwrap_or_default();
    if found.is_some_and(|found| found.complete)
        && tags.len() == 1
        && let Some(tag) = tags.first()
    {
        let mut resolved = image.clone();
        resolved.tag = Some(tag.clone());
        let classified = classify(&resolved, context)?;
        apply_classified(&mut link, classified);
        link.matching_tags = Some(tags);
        return Ok((link, Some(resolved)));
    }
    link.reason =
        Some("Add the release tag next to the digest to identify the release line.".into());
    if let Some(found) = found
        && !found.complete
    {
        link.tag_lookup_incomplete = Some(true);
    }
    if !tags.is_empty() {
        link.matching_tags = Some(tags);
    }
    Ok((link, None))
}

fn image_link(
    origin: &LinkOrigin,
    value: &str,
    context: &GraphContext,
) -> CoreResult<(LineageLink, Option<ImageReference>)> {
    let mut base = LineageLink {
        reference: origin.reference.clone(),
        resolved_reference: if origin.reference == value {
            None
        } else {
            Some(value.to_owned())
        },
        path: origin.path.clone(),
        line: origin.line,
        stage: origin.stage.clone(),
        repository: origin.repository.clone(),
        digest: None,
        parents: Vec::new(),
        relationship: origin.relationship.clone(),
        status: String::new(),
        rule_id: None,
        deadline: None,
        reason: None,
        base_os: None,
        matching_tags: None,
        tag_lookup_incomplete: None,
        producer: None,
    };
    let Some(image) = image_reference(value) else {
        apply_classified(&mut base, classify_unresolved(value));
        return Ok((base, None));
    };
    base.digest = image.digest.clone();
    if image.digest.is_some() && image.tag.is_none() {
        base.status = "unknown".into();
        return digest_link(base, &image, context);
    }
    let classified = classify(&image, context)?;
    apply_classified(&mut base, classified);
    Ok((base, Some(image)))
}

fn implied_base_os(image: &ImageReference) -> Option<Value> {
    if !is_official_application_image(image) {
        return None;
    }
    let Some(tag) = image.tag.as_deref() else {
        return Some(json!("no-data"));
    };
    if tag == "latest" {
        return Some(json!("no-data"));
    }
    let full = match &image.digest {
        Some(digest) => format!("{tag}@{digest}"),
        None => tag.to_owned(),
    };
    let result = velella_ebb::image_variants::base_image_of(
        &format!("pkg:docker/{}", image.repository),
        &full,
    );
    if result.get("status").and_then(Value::as_str) == Some("known") {
        Some(result)
    } else {
        Some(json!("no-data"))
    }
}

struct ChainBuilder<'a> {
    context: &'a GraphContext,
    stages: HashMap<String, usize>,
    ancestors: HashSet<String>,
    links: Vec<LineageLink>,
    truncated: bool,
}

impl<'a> ChainBuilder<'a> {
    fn new(context: &'a GraphContext) -> Self {
        Self {
            context,
            stages: HashMap::new(),
            ancestors: HashSet::new(),
            links: Vec::new(),
            truncated: false,
        }
    }

    fn append(&mut self, mut link: LineageLink, parent: Option<usize>) -> Option<usize> {
        if self.links.len() >= MAXIMUM_LINKS {
            self.truncated = true;
            return None;
        }
        if let Some(parent) = parent {
            link.parents.push(parent);
        }
        self.links.push(link);
        Some(self.links.len() - 1)
    }

    fn image(&mut self, origin: LinkOrigin, value: &str, parent: Option<usize>) -> CoreResult<()> {
        let (mut link, image) = image_link(&origin, value, self.context)?;
        let producer = image
            .as_ref()
            .and_then(|image| producer_for(&self.context.producers, image));
        if let Some(image) = &image
            && producer.is_none()
            && let Some(base_os) = implied_base_os(image)
        {
            link.base_os = Some(base_os);
        }
        let index = self.append(link, parent);
        let Some(index) = index else {
            return Ok(());
        };
        if let Some(producer) = producer {
            if let Some(producer_build) = &producer.build {
                self.links[index].producer = Some(Producer {
                    path: producer_build.evidence.path.clone(),
                    line: producer_build.evidence.line,
                    source: producer_build.evidence.source.clone(),
                    repository: producer
                        .inputs
                        .repository
                        .as_ref()
                        .map(|repository| repository.name.clone()),
                    commit: producer
                        .inputs
                        .repository
                        .as_ref()
                        .map(|repository| repository.commit.clone()),
                });
            }
            self.stage(&producer, Some(index))?;
        }
        Ok(())
    }

    fn alias(&mut self, origin: LinkOrigin, parent: Option<usize>) -> Option<usize> {
        let link = LineageLink {
            reference: origin.reference,
            resolved_reference: None,
            path: origin.path,
            line: origin.line,
            stage: origin.stage,
            repository: origin.repository,
            digest: None,
            parents: Vec::new(),
            relationship: origin.relationship,
            status: "not-applicable".into(),
            rule_id: None,
            deadline: None,
            reason: None,
            base_os: None,
            matching_tags: None,
            tag_lookup_incomplete: None,
            producer: None,
        };
        self.append(link, parent)
    }

    fn copy(
        &mut self,
        target: &BuildTarget,
        copy: &DockerfileCopy,
        parent: usize,
    ) -> CoreResult<()> {
        let origin = LinkOrigin {
            reference: copy.reference.clone(),
            path: target.document.path.clone(),
            line: copy.line,
            stage: target
                .document
                .stages
                .get(target.index)
                .map(|stage| stage.name.clone()),
            relationship: "copy".into(),
            repository: repository_of(&target.inputs),
        };
        if copy.stage.is_none() {
            self.image(origin, &copy.reference, Some(parent))?;
        } else {
            let index = self.alias(origin, Some(parent));
            if let Some(index) = index {
                let mut next = target.clone();
                next.index = copy.stage.unwrap_or(0);
                self.stage(&next, Some(index))?;
            }
        }
        Ok(())
    }

    fn stage(&mut self, target: &BuildTarget, parent: Option<usize>) -> CoreResult<()> {
        let document = target.document.clone();
        let Some(stage) = document.stages.get(target.index).cloned() else {
            return Ok(());
        };
        let key = target_key(target);
        if let Some(existing) = self.stages.get(&key).copied()
            && let Some(parent) = parent
        {
            if self.ancestors.contains(&key) {
                self.truncated = true;
            } else if let Some(link) = self.links.get_mut(existing) {
                link.parents.push(parent);
            }
            return Ok(());
        }
        let origin = LinkOrigin {
            reference: stage.reference.clone(),
            path: document.path.clone(),
            line: stage.line,
            stage: Some(stage.name.clone()),
            relationship: "from".into(),
            repository: repository_of(&target.inputs),
        };
        let next = self.links.len();
        if next >= MAXIMUM_LINKS {
            self.truncated = true;
            return Ok(());
        }
        self.ancestors.insert(key.clone());
        self.stages.insert(key.clone(), next);
        if stage.parent.is_none() && stage.resolved.to_lowercase() != "scratch" {
            self.image(origin, &stage.resolved, parent)?;
        } else {
            self.alias(origin, parent);
        }
        if self.links.len() > next {
            if let Some(parent_index) = stage.parent {
                let mut next_target = target.clone();
                next_target.index = parent_index;
                self.stage(&next_target, Some(next))?;
            }
            for copy in &stage.copies {
                if self.truncated && self.links.len() >= MAXIMUM_LINKS {
                    break;
                }
                self.copy(target, copy, next)?;
            }
        }
        self.ancestors.remove(&key);
        Ok(())
    }
}

fn emit_link(
    index: usize,
    links: &[LineageLink],
    ordered: &mut Vec<LineageLink>,
    indices: &mut HashMap<usize, usize>,
) -> CoreResult<usize> {
    if let Some(existing) = indices.get(&index) {
        return Ok(*existing);
    }
    let Some(link) = links.get(index) else {
        return Err(JsError::error("Invalid image lineage edge."));
    };
    let mut unique_parents: Vec<usize> = Vec::new();
    for parent in &link.parents {
        if !unique_parents.contains(parent) {
            unique_parents.push(*parent);
        }
    }
    let mut mapped = Vec::new();
    for parent in unique_parents {
        mapped.push(emit_link(parent, links, ordered, indices)?);
    }
    mapped.sort_unstable();
    let mut copy = link.clone();
    copy.parents = mapped;
    let next = ordered.len();
    ordered.push(copy);
    indices.insert(index, next);
    Ok(next)
}

pub fn in_dependency_order(links: &[LineageLink]) -> CoreResult<Vec<LineageLink>> {
    let mut ordered = Vec::new();
    let mut indices = HashMap::new();
    for index in 0..links.len() {
        emit_link(index, links, &mut ordered, &mut indices)?;
    }
    Ok(ordered)
}

fn describe_chain(builder: &ChainBuilder<'_>, mut origin: ImageChain) -> CoreResult<ImageChain> {
    origin.links = in_dependency_order(&builder.links)?;
    origin.truncated = builder.truncated.then_some(true);
    Ok(origin)
}

fn stage_chain(
    target: &BuildTarget,
    stage: &crate::port::detectors::container::parse_dockerfile::DockerfileStage,
    context: &GraphContext,
) -> CoreResult<ImageChain> {
    let mut builder = ChainBuilder::new(context);
    builder.stage(target, None)?;
    let image = target
        .build
        .as_ref()
        .map(|build| build.reference.clone())
        .unwrap_or_else(|| format!("{}:{}", target.document.path, stage.name));
    describe_chain(
        &builder,
        ImageChain {
            image,
            path: target.document.path.clone(),
            line: stage.line,
            stage: Some(stage.name.clone()),
            repository: repository_of(&target.inputs),
            links: Vec::new(),
            truncated: None,
        },
    )
}

fn document_chains(
    inputs: &LineageInputs,
    document: &LineageDocument,
    context: &GraphContext,
) -> CoreResult<Vec<ImageChain>> {
    if document.kind != "dockerfile" {
        let mut chains = Vec::new();
        for declaration in &document.declarations {
            let kind = declaration
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("");
            if kind != "image" && kind != "dynamic" {
                continue;
            }
            let value = declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("");
            let line = declaration.get("line").and_then(Value::as_u64).unwrap_or(1) as usize;
            let mut builder = ChainBuilder::new(context);
            let origin = LinkOrigin {
                reference: value.to_owned(),
                path: document.path.clone(),
                line,
                stage: None,
                relationship: "image".into(),
                repository: repository_of(inputs),
            };
            builder.image(origin, value, None)?;
            chains.push(describe_chain(
                &builder,
                ImageChain {
                    image: value.to_owned(),
                    path: document.path.clone(),
                    line,
                    stage: None,
                    repository: repository_of(inputs),
                    links: Vec::new(),
                    truncated: None,
                },
            )?);
        }
        return Ok(chains);
    }
    if document.stages.is_empty() {
        return Ok(Vec::new());
    }
    let last = document.stages.len() - 1;
    let targets = context
        .targets
        .get(&document_key(inputs, document))
        .cloned()
        .unwrap_or_default();
    let selected = if targets.iter().any(|target| target.index == last) {
        targets
    } else {
        let mut selected = targets;
        selected.push(BuildTarget {
            inputs: inputs.clone(),
            document: document.clone(),
            index: last,
            build: None,
        });
        selected
    };
    let mut chains = Vec::new();
    for target in selected {
        let Some(stage) = document.stages.get(target.index) else {
            continue;
        };
        chains.push(stage_chain(&target, stage, context)?);
    }
    Ok(chains)
}

pub fn build_image_lineage(
    repositories: &[LineageInputs],
    rules: &ImageRules,
    digest_tags: Option<&HashMap<String, DigestTags>>,
) -> CoreResult<ImageLineage> {
    let mut context = GraphContext {
        rules: rules.clone(),
        producers: HashMap::new(),
        targets: HashMap::new(),
        digest_tags: digest_tags.cloned().unwrap_or_default(),
    };
    for inputs in repositories {
        for target in published_targets(inputs) {
            index_target(&mut context, &target);
        }
    }
    let mut chains = Vec::new();
    for inputs in repositories {
        for document in &inputs.documents {
            chains.extend(document_chains(inputs, document, &context)?);
        }
    }
    Ok(ImageLineage {
        schema_version: "offing.lineage.v1".into(),
        chains,
    })
}

pub fn repository_lineage(path: &str) -> CoreResult<ImageLineage> {
    let inputs = read_lineage_inputs(path)?;
    let rules = load_image_rules()?;
    build_image_lineage(std::slice::from_ref(&inputs), &rules, None)
}

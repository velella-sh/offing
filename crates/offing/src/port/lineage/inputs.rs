//! Port of `src/lineage/inputs.ts`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::detectors::container::parse_compose::parse_compose;
use crate::port::detectors::container::parse_devcontainer::parse_devcontainer;
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileStage, parse_dockerfile_build,
};
use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::detectors::github_actions_matrix::{
    Document, Node, map_get, parse_document, scalar_key_text,
};
use crate::port::paths::child_posix_path;
use crate::port::required::{CoreResult, js_trim};

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const MAXIMUM_WORKFLOWS: usize = 200;
const MAXIMUM_BUILDS: usize = 2000;
const MAXIMUM_TAGS_PER_STEP: usize = 128;
const MAXIMUM_FILE_BYTES: u64 = 1_000_000;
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

static DOCKERFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Dockerfile|Containerfile)|\.(?:Dockerfile|Containerfile)$").unwrap()
});
static COMPOSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:docker-)?compose(?:\.[A-Za-z0-9_.-]+)?\.ya?ml$").unwrap()
});
static WORKFLOW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\.github/workflows/[^/]+\.ya?ml$").unwrap());
static BUILD_PUSH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^docker/build-push-action@[^\s$]+$").unwrap());
static REPOSITORY_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9_./@+-]+$").unwrap());

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineageDocument {
    pub path: String,
    pub kind: String,
    pub stages: Vec<DockerfileStage>,
    pub declarations: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildEvidence {
    pub path: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageBuild {
    pub reference: String,
    pub path: String,
    pub stage: usize,
    pub evidence: BuildEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineageRepository {
    pub name: String,
    pub host: String,
    pub commit: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineageInputs {
    pub documents: Vec<LineageDocument>,
    pub builds: Vec<ImageBuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<LineageRepository>,
}

#[derive(Clone, Debug, Default)]
pub struct Files {
    pub documents: Vec<String>,
    pub workflows: Vec<String>,
}

fn find_files(root: &str) -> Files {
    let mut files = Files::default();
    fn walk(root: &str, prefix: &str, depth: usize, files: &mut Files) {
        if depth > MAXIMUM_DEPTH || files.documents.len() >= MAXIMUM_FILES {
            return;
        }
        let directory = if prefix.is_empty() {
            root.to_owned()
        } else {
            format!("{}/{}", root.trim_end_matches('/'), prefix)
        };
        let Ok(entries) = std::fs::read_dir(&directory) else {
            return;
        };
        let mut children: Vec<(String, bool, bool)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let file_type = entry.file_type().ok()?;
                Some((
                    entry.file_name().to_string_lossy().into_owned(),
                    file_type.is_dir(),
                    file_type.is_file(),
                ))
            })
            .collect();
        children.sort_by(|left, right| locale_compare(&left.0, &right.0));
        for (name, is_dir, is_file) in children {
            if files.documents.len() >= MAXIMUM_FILES {
                break;
            }
            let path = child_posix_path(prefix, &name).unwrap_or_default();
            if is_dir && !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(root, &path, depth + 1, files);
            } else if is_file
                && WORKFLOW.is_match(&path)
                && files.workflows.len() < MAXIMUM_WORKFLOWS
            {
                files.workflows.push(path);
            } else if is_file
                && (DOCKERFILE.is_match(&name)
                    || COMPOSE.is_match(&name)
                    || name == "devcontainer.json")
            {
                files.documents.push(path);
            }
        }
    }
    walk(root, "", 0, &mut files);
    files
}

fn read_bounded(root: &str, path: &str) -> Option<String> {
    let file = Path::new(root).join(path);
    let metadata = std::fs::symlink_metadata(&file).ok()?;
    if !metadata.is_file() || metadata.len() > MAXIMUM_FILE_BYTES {
        return None;
    }
    std::fs::read(&file)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn declaration_values<T: Serialize>(items: Vec<T>) -> Vec<Value> {
    items
        .into_iter()
        .filter_map(|item| serde_json::to_value(item).ok())
        .collect()
}

fn read_document(path: &str, contents: &str) -> CoreResult<LineageDocument> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if COMPOSE.is_match(name) {
        return Ok(LineageDocument {
            kind: "compose".into(),
            path: path.to_owned(),
            stages: Vec::new(),
            declarations: declaration_values(parse_compose(contents)?),
        });
    }
    if name == "devcontainer.json" {
        return Ok(LineageDocument {
            kind: "devcontainer".into(),
            path: path.to_owned(),
            stages: Vec::new(),
            declarations: declaration_values(parse_devcontainer(contents)?),
        });
    }
    let build = parse_dockerfile_build(contents, true);
    Ok(LineageDocument {
        kind: "dockerfile".into(),
        path: path.to_owned(),
        stages: build.stages,
        declarations: declaration_values(build.declarations),
    })
}

fn string_value(document: &Document, map: &Node, key: &str) -> Option<String> {
    let node = map_get(map, key)?;
    let node = crate::port::detectors::github_actions_matrix::follow(document, Some(node))?;
    match &node.kind {
        crate::port::detectors::github_actions_matrix::NodeKind::Scalar(scalar) => {
            match &scalar.value {
                crate::port::detectors::github_actions_matrix::ScalarValue::String(text) => {
                    Some(text.clone())
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn posix_normalize(value: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let absolute = value.starts_with('/');
    for segment in value.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if joined.is_empty() {
        if absolute {
            "/".to_owned()
        } else {
            ".".to_owned()
        }
    } else if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

fn posix_join(left: &str, right: &str) -> String {
    if left.is_empty() {
        posix_normalize(right)
    } else if right.is_empty() {
        posix_normalize(left)
    } else {
        posix_normalize(&format!("{left}/{right}"))
    }
}

fn repository_path(value: &str) -> Option<String> {
    if !REPOSITORY_PATH.is_match(value)
        || value.starts_with('/')
        || value.split('/').any(|part| part == "..")
    {
        return None;
    }
    Some(posix_normalize(value))
}

fn build_file(document: &Document, inputs: &Node) -> Option<String> {
    let context = string_value(document, inputs, "context").or_else(|| {
        Some(if map_get(inputs, "context").is_some() {
            String::new()
        } else {
            ".".into()
        })
    })?;
    let literal_context = repository_path(&context);
    if literal_context.is_none() && context != "{{defaultContext}}" {
        return None;
    }
    let file = string_value(document, inputs, "file");
    if file.is_none() && map_get(inputs, "file").is_none() {
        Some(posix_join(
            literal_context.as_deref().unwrap_or("."),
            "Dockerfile",
        ))
    } else {
        repository_path(file.as_deref().unwrap_or(""))
    }
}

fn normalize_url(value: &str) -> Option<String> {
    let (scheme, rest) = value.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let rest = rest.strip_prefix("//")?;
    let slash = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..slash];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let tail = &rest[slash..];
    if tail.contains('?') || tail.contains('#') {
        return None;
    }
    let mut pathname = if tail.is_empty() {
        "/".to_owned()
    } else {
        tail.to_owned()
    };
    if pathname.ends_with('/') {
        pathname.pop();
    }
    if let Some(stripped) = pathname.strip_suffix(".git") {
        pathname = stripped.to_owned();
    }
    Some(format!("https://{}{pathname}", authority.to_lowercase()))
}

fn source_label(values: &[String]) -> Option<Option<String>> {
    if values.is_empty() {
        return Some(None);
    }
    let mut unique: Vec<String> = Vec::new();
    for value in values {
        let normalized = normalize_url(value)?;
        if !unique.contains(&normalized) {
            unique.push(normalized);
        }
    }
    if unique.len() == 1 {
        Some(Some(unique[0].clone()))
    } else {
        None
    }
}

fn build_stage(document: &Document, inputs: &Node, lineage_document: &LineageDocument) -> i64 {
    let target = string_value(document, inputs, "target");
    if target.is_none() && map_get(inputs, "target").is_none() {
        return lineage_document.stages.len() as i64 - 1;
    }
    let target = target.unwrap_or_default().to_lowercase();
    lineage_document
        .stages
        .iter()
        .position(|stage| stage.name.to_lowercase() == target)
        .map(|index| index as i64)
        .unwrap_or(-1)
}

fn builds_from_step(
    document: &Document,
    step: &Node,
    workflow: &str,
    documents: &HashMap<String, LineageDocument>,
) -> Vec<ImageBuild> {
    let uses = string_value(document, step, "uses").unwrap_or_default();
    if !BUILD_PUSH.is_match(&uses) {
        return Vec::new();
    }
    let Some(inputs) = map_get(step, "with") else {
        return Vec::new();
    };
    let Some(inputs) =
        crate::port::detectors::github_actions_matrix::follow(document, Some(inputs))
    else {
        return Vec::new();
    };
    if !inputs.is_map()
        || map_get(&inputs, "build-args").is_some()
        || map_get(&inputs, "build-contexts").is_some()
    {
        return Vec::new();
    }
    let Some(tags) = map_get(&inputs, "tags") else {
        return Vec::new();
    };
    let Some(tags) = crate::port::detectors::github_actions_matrix::follow(document, Some(tags))
    else {
        return Vec::new();
    };
    let Some(tags_scalar) = tags.scalar() else {
        return Vec::new();
    };
    let crate::port::detectors::github_actions_matrix::ScalarValue::String(tags_value) =
        &tags_scalar.value
    else {
        return Vec::new();
    };
    let Some(path) = build_file(document, &inputs) else {
        return Vec::new();
    };
    let Some(lineage_document) = documents.get(&path) else {
        return Vec::new();
    };
    if lineage_document.stages.is_empty() {
        return Vec::new();
    }
    let stage = build_stage(document, &inputs, lineage_document);
    if stage < 0 {
        return Vec::new();
    }
    let stage = stage as usize;
    let Some(selected) = lineage_document.stages.get(stage) else {
        return Vec::new();
    };
    let labels: Vec<String> = string_value(document, &inputs, "labels")
        .unwrap_or_default()
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter_map(|label| {
            let trimmed = js_trim(label);
            trimmed
                .strip_prefix("org.opencontainers.image.source=")
                .map(str::to_owned)
        })
        .collect();
    let mut all_labels = selected.source_labels.clone();
    all_labels.extend(labels);
    let Some(source) = source_label(&all_labels) else {
        return Vec::new();
    };
    let line = tags.line;
    let mut builds = Vec::new();
    for reference in tags_value
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter(|value| !value.is_empty())
        .take(MAXIMUM_TAGS_PER_STEP)
    {
        let Ok(Some(image)) = parse_image_reference(reference) else {
            continue;
        };
        if image.get("tag").and_then(Value::as_str).is_none() || image.get("digest").is_some() {
            continue;
        }
        builds.push(ImageBuild {
            reference: reference.to_owned(),
            path: lineage_document.path.clone(),
            stage,
            evidence: BuildEvidence {
                path: workflow.to_owned(),
                line,
                source: source.clone(),
            },
        });
    }
    builds
}

fn read_builds(
    contents: &str,
    workflow: &str,
    documents: &HashMap<String, LineageDocument>,
) -> Vec<ImageBuild> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(jobs) = map_get(&document.contents, "jobs") else {
        return Vec::new();
    };
    let Some(jobs) = crate::port::detectors::github_actions_matrix::follow(&document, Some(jobs))
    else {
        return Vec::new();
    };
    if !jobs.is_map() {
        return Vec::new();
    }
    let mut builds = Vec::new();
    for job in jobs.map_entries().unwrap_or(&[]) {
        let Some(job) =
            crate::port::detectors::github_actions_matrix::follow(&document, Some(&job.value))
        else {
            continue;
        };
        if !job.is_map() {
            continue;
        }
        let Some(steps) = map_get(&job, "steps") else {
            continue;
        };
        let Some(steps) =
            crate::port::detectors::github_actions_matrix::follow(&document, Some(steps))
        else {
            continue;
        };
        let Some(items) = steps.seq_items() else {
            continue;
        };
        for step in items {
            let Some(step) =
                crate::port::detectors::github_actions_matrix::follow(&document, Some(step))
            else {
                continue;
            };
            if step.is_map() {
                builds.extend(builds_from_step(&document, &step, workflow, documents));
            }
        }
    }
    builds
}

/// Reads the Dockerfiles, Compose files, devcontainers, and build declarations of one repository.
pub fn read_lineage_inputs(root: &str) -> CoreResult<LineageInputs> {
    let files = find_files(root);
    let mut documents: indexmap::IndexMap<String, LineageDocument> = indexmap::IndexMap::new();
    for path in &files.documents {
        if let Some(contents) = read_bounded(root, path) {
            documents.insert(path.clone(), read_document(path, &contents)?);
        }
    }
    let mut builds = Vec::new();
    if !documents.is_empty() {
        let lookup: HashMap<String, LineageDocument> = documents
            .iter()
            .map(|(path, document)| (path.clone(), document.clone()))
            .collect();
        for path in &files.workflows {
            if builds.len() >= MAXIMUM_BUILDS {
                break;
            }
            if let Some(contents) = read_bounded(root, path) {
                let mut found = read_builds(&contents, path, &lookup);
                let remaining = MAXIMUM_BUILDS - builds.len();
                if found.len() > remaining {
                    found.truncate(remaining);
                }
                builds.extend(found);
            }
        }
    }
    let _ = (scalar_key_text, HashMap::<String, String>::new());
    Ok(LineageInputs {
        documents: documents.into_values().collect(),
        builds,
        repository: None,
    })
}

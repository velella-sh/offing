//! Port of `src/drift/production-claims.ts`.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::detectors::github_actions_matrix::to_js;
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::detectors::serverless::parse_template::named_functions;
use crate::port::detectors::terraform::hcl::{
    HclAttributeValue, HclBlock, HclSource, attribute_values, direct_blocks, prepare_hcl,
};
use crate::port::inventory::k8s_workloads;
use crate::port::paths::relative_posix;
use crate::port::source_files::MAXIMUM_FILE_BYTES;

const MAXIMUM_FILES: usize = 5000;

static YAML_EXTENSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.(?:tf|ya?ml)$").expect("yaml extension"));
static TEMPLATE_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|/)template\.ya?ml$").expect("template path"));
static KUSTOMIZATION_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|/)kustomization\.ya?ml$").expect("kustomization path"));
static BLOCK_HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*"([^"\n]+)""#).expect("block header"));

const SKIPPED: [&str; 19] = [
    ".git",
    ".hg",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".terraform",
    ".tox",
    ".venv",
    "__fixtures__",
    "build",
    "coverage",
    "dist",
    "fixtures",
    "node_modules",
    "target",
    "testdata",
    "vendor",
    "venv",
    "vendor",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub path: String,
    pub line: u64,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Claim {
    pub name: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub evidence: Evidence,
}

/// ```typescript
/// files(directory: string, found: string[] = []): Promise<string[]>
/// ```
pub fn files(directory: &str, found: &mut Vec<String>) -> Vec<String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries.filter_map(Result::ok).collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    let mut sorted = entries;
    sorted.sort_by(|left, right| {
        let left = left.file_name().to_string_lossy().into_owned();
        let right = right.file_name().to_string_lossy().into_owned();
        locale_compare(&left, &right)
    });
    for entry in sorted {
        if found.len() >= MAXIMUM_FILES {
            break;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = Path::new(directory).join(&name);
        let path_text = path.to_string_lossy().into_owned();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        if file_type.is_dir() && !SKIPPED.contains(&name.as_str()) {
            files(&path_text, found);
        } else if file_type.is_file() && YAML_EXTENSION.is_match(&name) {
            found.push(path_text);
        }
    }
    found.clone()
}

/// ```typescript
/// literalOf(attributes: readonly HclAttributeValue[], name: string): string | undefined
/// ```
pub fn literal_of(attributes: &[HclAttributeValue], name: &str) -> Option<String> {
    attributes
        .iter()
        .find(|attribute| attribute.name == name)
        .filter(|attribute| attribute.literal)
        .map(|attribute| attribute.value.clone())
}

struct TerraformShape {
    subject: &'static str,
    names: &'static [&'static str],
    versions: &'static [&'static str],
}

fn terraform_shape(block: &HclBlock, attributes: &[HclAttributeValue]) -> Option<TerraformShape> {
    let resource_type = BLOCK_HEADER
        .captures(&block.header)
        .and_then(|captures| captures.get(1))
        .map(|capture| capture.as_str());
    if block.name == "resource" && resource_type == Some("aws_lambda_function") {
        return Some(TerraformShape {
            subject: "lambda",
            names: &["function_name"],
            versions: &["runtime"],
        });
    }
    if block.name == "resource" && resource_type == Some("aws_eks_cluster") {
        return Some(TerraformShape {
            subject: "eks",
            names: &["name"],
            versions: &["version"],
        });
    }
    if block.name == "module"
        && literal_of(attributes, "source")
            .is_some_and(|source| source.contains("terraform-aws-modules/eks/aws"))
    {
        return Some(TerraformShape {
            subject: "eks",
            names: &["cluster_name", "name"],
            versions: &["cluster_version", "kubernetes_version"],
        });
    }
    None
}

/// ```typescript
/// terraformClaim(hcl: HclSource, block: HclBlock, path: string): Claim | undefined
/// ```
pub fn terraform_claim(hcl: &HclSource, block: &HclBlock, path: &str) -> Option<Claim> {
    let attributes = attribute_values(hcl, block.body_start, block.body_end);
    let shape = terraform_shape(block, &attributes)?;
    let name = shape
        .names
        .iter()
        .find_map(|key| literal_of(&attributes, key))?;
    let version = attributes
        .iter()
        .find(|attribute| shape.versions.contains(&attribute.name.as_str()))?;
    Some(Claim {
        name,
        subject: shape.subject.into(),
        value: if version.literal {
            Some(version.value.clone())
        } else {
            None
        },
        evidence: Evidence {
            path: path.to_owned(),
            line: version.line as u64,
            source: format!("Terraform {}", version.name),
        },
    })
}

/// ```typescript
/// terraformClaims(contents: string, path: string): Claim[]
/// ```
pub fn terraform_claims(contents: &str, path: &str) -> Vec<Claim> {
    let Some(hcl) = prepare_hcl(contents) else {
        return Vec::new();
    };
    direct_blocks(&hcl, 0, hcl.source.len())
        .iter()
        .filter_map(|block| terraform_claim(&hcl, block, path))
        .collect()
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// field(value: unknown, key: string): unknown
/// ```
pub fn field(value: &Value, key: &str) -> Value {
    match value {
        Value::Array(items) => key
            .parse::<usize>()
            .ok()
            .and_then(|index| items.get(index))
            .cloned()
            .unwrap_or(Value::Null),
        _ => value.get(key).cloned().unwrap_or(Value::Null),
    }
}

/// ```typescript
/// overriddenImages(contents: string): string[]
///
/// Kustomization image names the deploy rewrites.
pub fn overridden_images(contents: &str) -> Vec<String> {
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let value = to_js(&document, &document.contents);
    let images = field(&value, "images");
    let Some(images) = images.as_array() else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for image in images {
        let name = field(image, "name");
        if let Some(name) = name.as_str()
            && let Ok(Some(reference)) = parse_image_reference(name)
            && let Some(repository) = reference.get("repository").and_then(Value::as_str)
        {
            output.push(repository.to_owned());
        }
    }
    output
}

/// ```typescript
/// valueAt(document: unknown, pointer: string): unknown
/// ```
pub fn value_at(document: &Value, pointer: &str) -> Value {
    pointer
        .split('/')
        .skip(1)
        .map(|part| part.replace("~1", "/").replace("~0", "~"))
        .fold(document.clone(), |value, key| field(&value, &key))
}

/// ```typescript
/// imageTag(document: unknown, pointer: string): string | undefined
/// ```
pub fn image_tag(document: &Value, pointer: &str) -> Option<String> {
    let reference = value_at(document, pointer);
    let reference = reference.as_str()?;
    parse_image_reference(reference)
        .ok()
        .flatten()?
        .get("tag")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// ```typescript
/// manifestClaims(contents: string, path: string): Claim[]
/// ```
pub fn manifest_claims(contents: &str, path: &str) -> Vec<Claim> {
    let mut claims = Vec::new();
    for document in yaml::parse_all(contents) {
        let Ok(document) = document else {
            continue;
        };
        if !document.contents.is_map() {
            continue;
        }
        let line = document.contents.line as u64;
        let value = to_js(&document, &document.contents);
        let list = serde_json::json!({ "kind": "List", "items": [value] });
        if !k8s_workloads::detect(&list) {
            continue;
        }
        for item in k8s_workloads::items(&list, path) {
            if !item.purl.starts_with("pkg:docker/") {
                continue;
            }
            let value = image_tag(&list, &item.pointer);
            claims.push(Claim {
                name: item.resource,
                subject: item.purl["pkg:docker/".len()..].to_owned(),
                value,
                evidence: Evidence {
                    path: path.to_owned(),
                    line,
                    source: "Kubernetes manifest image".into(),
                },
            });
        }
    }
    claims
}

/// ```typescript
/// claimsIn(contents: string, path: string): Claim[]
/// ```
pub fn claims_in(contents: &str, path: &str) -> Vec<Claim> {
    if path.ends_with(".tf") {
        return terraform_claims(contents, path);
    }
    if TEMPLATE_PATH.is_match(path) {
        return named_functions(contents)
            .into_iter()
            .map(|function| Claim {
                name: function.name,
                subject: "lambda".into(),
                value: function.runtime,
                evidence: Evidence {
                    path: path.to_owned(),
                    line: function.line as u64,
                    source: "CloudFormation Runtime".into(),
                },
            })
            .collect();
    }
    manifest_claims(contents, path)
}

/// ```typescript
/// repositoryClaims(root: string): Promise<Claim[]>
/// ```
pub fn repository_claims(root: &str) -> Vec<Claim> {
    let mut found = Vec::new();
    let mut overridden: HashSet<String> = HashSet::new();
    let mut claims: Vec<Claim> = Vec::new();
    for file in files(root, &mut found) {
        let size = std::fs::metadata(&file).map(|meta| meta.len()).unwrap_or(0);
        if size > MAXIMUM_FILE_BYTES {
            continue;
        }
        let contents = match std::fs::read(&file) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(_) => continue,
        };
        let path = relative_posix(root, &file).unwrap_or_else(|_| file.clone());
        if KUSTOMIZATION_PATH.is_match(&path) {
            for image in overridden_images(&contents) {
                overridden.insert(image);
            }
        } else {
            claims.extend(claims_in(&contents, &path));
        }
    }
    claims
        .into_iter()
        .map(|claim| {
            if overridden.contains(&claim.subject) {
                Claim {
                    name: claim.name,
                    subject: claim.subject,
                    value: None,
                    evidence: claim.evidence,
                }
            } else {
                claim
            }
        })
        .collect()
}

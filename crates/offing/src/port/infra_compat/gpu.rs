//! Port of `src/infra-compat/gpu.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::offing_error::{PortError, PortResult};

use crate::port::compat_check::support::{
    FactExtra, Repository, RepositoryFile, VersionFact, fact, incompatibility, nearest, versions_of,
};
use crate::types::Incompatibility;

const CUDA: &str = "pkg:generic/nvidia/cuda";
const DRIVER: &str = "pkg:generic/nvidia/driver";

static FRAMEWORK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^pkg:pypi/(?:torch|tensorflow(?:-gpu)?)$").expect("framework"));
static CUDA_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\d+").expect("cuda tag"));
static PYTORCH_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+\.\d+\.\d+)-cuda(\d+\.\d+)").expect("pytorch tag"));
static TENSORFLOW_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+\.\d+\.\d+)-gpu").expect("tensorflow tag"));
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*#").expect("comment"));
static DRIVER_PACKAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bnvidia-(?:driver|headless)-(\d{3})\b").expect("driver package")
});
static CUDA_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^\s*(?:ENV|ARG)\s+CUDA_VERSION[= ]["']?(\d+\.\d+)"#).expect("cuda version")
});
static DOCKERFILE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)Dockerfile|Containerfile").expect("dockerfile name"));

fn ebb_error(error: velella_ebb::errors::EbbError) -> PortError {
    PortError::named("EbbError", error.code.as_str(), error.message)
}

fn line_extra() -> FactExtra {
    FactExtra {
        line: Some(true),
        build: None,
        workspace: None,
    }
}

/// ```typescript
/// imageFacts(file: RepositoryFile, value: string, line: number): VersionFact[]
/// ```
pub fn image_facts(file: &RepositoryFile, value: &str, line: f64) -> Vec<VersionFact> {
    let Some(image) = parse_image_reference(value).ok().flatten() else {
        return Vec::new();
    };
    let Some(registry) = image.get("registry").and_then(Value::as_str) else {
        return Vec::new();
    };
    let repository = image
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(tag) = image.get("tag").and_then(Value::as_str) else {
        return Vec::new();
    };
    let _ = registry;
    if repository == "nvidia/cuda" {
        return match CUDA_TAG.find(tag) {
            Some(found) => vec![fact(file, CUDA, found.as_str(), line, line_extra())],
            None => Vec::new(),
        };
    }
    if repository == "pytorch/pytorch" {
        let Some(captures) = PYTORCH_TAG.captures(tag) else {
            return Vec::new();
        };
        let (Some(torch), Some(cuda)) = (captures.get(1), captures.get(2)) else {
            return Vec::new();
        };
        let build = format!("cu{}", cuda.as_str().replace('.', ""));
        return vec![
            fact(
                file,
                "pkg:pypi/torch",
                torch.as_str(),
                line,
                FactExtra {
                    line: None,
                    build: Some(build),
                    workspace: None,
                },
            ),
            fact(file, CUDA, cuda.as_str(), line, line_extra()),
        ];
    }
    if repository == "tensorflow/tensorflow"
        && let Some(captures) = TENSORFLOW_TAG.captures(tag)
        && let Some(version) = captures.get(1)
    {
        return vec![fact(
            file,
            "pkg:pypi/tensorflow",
            version.as_str(),
            line,
            FactExtra::default(),
        )];
    }
    Vec::new()
}

/// ```typescript
/// dockerfileFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn dockerfile_facts(file: &RepositoryFile) -> Vec<VersionFact> {
    let mut facts: Vec<VersionFact> = parse_dockerfile(&file.contents)
        .into_iter()
        .filter_map(|declaration| match declaration {
            DockerfileDeclaration::Image { value, line } => {
                Some(image_facts(file, &value, line as f64))
            }
            _ => None,
        })
        .flatten()
        .collect();
    for (index, text) in file.contents.split('\n').enumerate() {
        let text = text.strip_suffix('\r').unwrap_or(text);
        if COMMENT.is_match(text) {
            continue;
        }
        let line = (index + 1) as f64;
        if let Some(captures) = DRIVER_PACKAGE.captures(text)
            && let Some(driver) = captures.get(1)
        {
            facts.push(fact(file, DRIVER, driver.as_str(), line, line_extra()));
        }
        if let Some(captures) = CUDA_VERSION.captures(text)
            && let Some(cuda) = captures.get(1)
        {
            facts.push(fact(file, CUDA, cuda.as_str(), line, line_extra()));
        }
    }
    facts
}

/// ```typescript
/// frameworkResults(framework: VersionFact, other: VersionFact)
/// ```
pub fn framework_results(framework: &VersionFact, other: &VersionFact) -> PortResult<Vec<Value>> {
    let mut results = Vec::new();
    for version in versions_of(other) {
        let mut query = Map::new();
        query.insert(
            "subject".into(),
            Value::String(format!(
                "pkg:pypi/{}",
                framework.purl.replace("pkg:pypi/", "")
            )),
        );
        query.insert("version".into(), Value::String(framework.version.clone()));
        query.insert("os".into(), Value::String("linux".into()));
        if let Some(build) = &framework.build {
            query.insert("build".into(), Value::String(build.clone()));
        }
        if other.purl == DRIVER {
            query.insert("driver".into(), Value::String(version));
        } else {
            let cuda: Vec<&str> = version.split('.').take(2).collect();
            query.insert("cuda".into(), Value::String(cuda.join(".")));
        }
        let result =
            velella_ebb::compat::supports_query(&Value::Object(query)).map_err(ebb_error)?;
        results.push(result);
    }
    Ok(results)
}

/// ```typescript
/// frameworkPair(framework: VersionFact, other: VersionFact): Incompatibility | undefined
/// ```
pub fn framework_pair(
    framework: &VersionFact,
    other: &VersionFact,
) -> PortResult<Option<Incompatibility>> {
    let results = framework_results(framework, other)?;
    let Some(first) = results.first() else {
        return Ok(None);
    };
    let source = first
        .get("evidence")
        .and_then(Value::as_array)
        .and_then(|evidence| evidence.first())
        .and_then(|entry| entry.get("source"))
        .cloned();
    let Some(source) = source else {
        return Ok(None);
    };
    if results
        .iter()
        .any(|result| result.get("status").and_then(Value::as_str) != Some("not-supported"))
    {
        return Ok(None);
    }
    let reason = first
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Ok(Some(incompatibility(
        crate::types::IncompatibilityDomain::Gpu,
        framework,
        other,
        reason,
        &source,
    )))
}

/// ```typescript
/// cudaPair(cuda: VersionFact, driver: VersionFact): Incompatibility | undefined
/// ```
pub fn cuda_pair(cuda: &VersionFact, driver: &VersionFact) -> PortResult<Option<Incompatibility>> {
    let mut row: Option<Value> = None;
    let options = serde_json::json!({ "scope": "linux-minor" });
    for version in versions_of(cuda) {
        for driver_version in versions_of(driver) {
            let result = velella_ebb::compat::supports(
                CUDA,
                &version,
                DRIVER,
                &driver_version,
                Some(&options),
            )
            .map_err(ebb_error)?;
            if result.get("status").and_then(Value::as_str) != Some("not-supported") {
                return Ok(None);
            }
            row = result.get("row").cloned();
        }
    }
    let Some(row) = row else {
        return Ok(None);
    };
    let vers = row
        .get("requires")
        .and_then(Value::as_array)
        .and_then(|requirements| {
            requirements
                .iter()
                .find(|requirement| requirement.get("purl").and_then(Value::as_str) == Some(DRIVER))
        })
        .and_then(|requirement| requirement.get("vers").and_then(Value::as_str));
    let Some(vers) = vers else {
        return Ok(None);
    };
    let source = row.get("source").cloned().unwrap_or(Value::Null);
    Ok(Some(incompatibility(
        crate::types::IncompatibilityDomain::Gpu,
        cuda,
        driver,
        vers,
        &source,
    )))
}

/// ```typescript
/// evaluateGpu(repository: Repository, versionFacts: readonly VersionFact[]): Promise<Incompatibility[]>
/// ```
pub fn evaluate_gpu(
    repository: &Repository,
    version_facts: &[VersionFact],
) -> PortResult<Vec<Incompatibility>> {
    let dockerfiles = repository.read(&|name, _| DOCKERFILE_NAME.is_match(name))?;
    let mut facts = version_facts.to_vec();
    for file in &dockerfiles {
        facts.extend(dockerfile_facts(file));
    }
    let cudas: Vec<VersionFact> = facts
        .iter()
        .filter(|entry| entry.purl == CUDA)
        .cloned()
        .collect();
    let drivers: Vec<VersionFact> = facts
        .iter()
        .filter(|entry| entry.purl == DRIVER)
        .cloned()
        .collect();
    let mut found = Vec::new();
    let frameworks: Vec<VersionFact> = facts
        .iter()
        .filter(|entry| FRAMEWORK.is_match(&entry.purl))
        .cloned()
        .collect();
    for framework in &frameworks {
        let toolkits = if framework.build.is_none() {
            nearest(framework, &cudas)
        } else {
            Vec::new()
        };
        let mut others = toolkits;
        others.extend(nearest(framework, &drivers));
        for other in &others {
            if let Some(pair) = framework_pair(framework, other)? {
                found.push(pair);
            }
        }
    }
    for cuda in &cudas {
        for driver in nearest(cuda, &drivers) {
            if let Some(pair) = cuda_pair(cuda, &driver)? {
                found.push(pair);
            }
        }
    }
    Ok(found)
}

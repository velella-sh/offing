//! Port of `src/drift/go.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::go::parse_go_mod::parse_go_mod;
use crate::port::detectors::go::parse_go_work::parse_go_work;
use crate::port::drift::dockerfile_arg::arg_images;
use crate::port::drift::types::{
    DriftCollector, PinKind, RuntimePin, js_is_whitespace, js_trim, map_node, node_text,
    parse_image_ref, path_basename, posix_dirname, read_text_optional, split_crlf_lines,
    walk_files, yaml_document,
};
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;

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

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.ya?ml$").expect("workflow"));
static SETUP_GO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^actions/setup-go@").expect("setup go"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static GO_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\.\d+(?:\.\d+)?(?:rc\d+)?$").expect("go version"));
static DOCKER_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d+)\.(\d+)(?:\.\d+)?(?:rc\d+)?([-+].*)?$").expect("docker tag")
});
static RELEASE_FROM_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:go)?(\d+)\.(\d+)(?:\.\d+)?(?:rc\d+)?$").expect("go release"));
static SOURCE_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:ref|path):").expect("source prefix"));
static ALIGN_TOOLCHAIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*toolchain\s+)(\S+)(.*)$").expect("align toolchain"));
static ALIGN_GO_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)(\S+)(\s*(?:#.*)?)$").expect("align go version"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*golang\s+)(\S+)(\s*(?:#.*)?)$").expect("align tools"));
static ALIGN_FROM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$").expect("align from"));
static ALIGN_SETUP_GO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(\s*(?:-\s+)?go-version:\s*)(["']?)([^"'\s#]+)(["']?)(.*)$"#)
        .expect("align setup go")
});

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    if name == "go.mod" {
        Some("go-mod")
    } else if name == "go.work" {
        Some("go-work")
    } else if name == ".go-version" {
        Some("go-version")
    } else if name == ".tool-versions" {
        Some("tool-versions")
    } else if DOCKERFILE_NAME.is_match(name) {
        Some("dockerfile")
    } else if name == ".gitlab-ci.yml" {
        Some("gitlab")
    } else if name == "azure-pipelines.yml" {
        Some("azure")
    } else if name == "config.yml" && path_basename(directory) == ".circleci" {
        Some("circleci")
    } else if WORKFLOW_NAME.is_match(name)
        && path_basename(directory) == "workflows"
        && path_basename(&posix_dirname(directory)) == ".github"
    {
        Some("workflow")
    } else {
        None
    }
}

fn normalize_number(digits: &str) -> String {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn release_from_version(value: &str) -> Option<String> {
    let captures = RELEASE_FROM_VERSION.captures(js_trim(value))?;
    Some(format!(
        "{}.{}",
        normalize_number(captures.get(1)?.as_str()),
        normalize_number(captures.get(2)?.as_str())
    ))
}

struct DockerRelease {
    release: Option<String>,
    variant: String,
}

fn release_from_docker_tag(tag: &str) -> DockerRelease {
    match DOCKER_TAG.captures(tag) {
        Some(captures) => DockerRelease {
            release: Some(format!(
                "{}.{}",
                normalize_number(captures.get(1).map(|m| m.as_str()).unwrap_or("0")),
                normalize_number(captures.get(2).map(|m| m.as_str()).unwrap_or("0"))
            )),
            variant: captures.get(3).map(|m| m.as_str()).unwrap_or("").to_owned(),
        },
        None => DockerRelease {
            release: None,
            variant: String::new(),
        },
    }
}

fn version_pin(path: &str, line: usize, source: &str, raw: &str, kind: PinKind) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    if let Some(release) = release_from_version(raw) {
        pin.release = Some(release);
    } else {
        pin.unresolved = Some(format!("\"{raw}\" is not a Go release number"));
    }
    pin
}

fn golang_image_tag(value: &str) -> Option<Option<String>> {
    if let Some(reference) = parse_image_ref(value) {
        if reference.registry != "docker.io" || reference.repository != "library/golang" {
            return None;
        }
        return Some(reference.tag);
    }
    let without_digest = value.split('@').next().unwrap_or("");
    let slash = without_digest.rfind('/').map(|i| i as isize).unwrap_or(-1);
    let colon = without_digest.rfind(':').map(|i| i as isize).unwrap_or(-1);
    let repository = if colon > slash {
        &without_digest[..colon as usize]
    } else {
        without_digest
    }
    .to_lowercase();
    if repository != "golang"
        && repository != "library/golang"
        && repository != "docker.io/library/golang"
    {
        return None;
    }
    Some(if colon > slash {
        Some(without_digest[colon as usize + 1..].to_owned())
    } else {
        None
    })
}

fn image_pin(path: &str, line: usize, source: &str, value: &str) -> Option<RuntimePin> {
    let tag = golang_image_tag(value)?;
    match tag {
        None => Some({
            let mut pin = RuntimePin::new(path, line, source, value, PinKind::Pin);
            pin.unresolved =
                Some("the image has no tag, so it follows the latest release".to_owned());
            pin
        }),
        Some(tag) => {
            let parts = release_from_docker_tag(&tag);
            let mut pin = RuntimePin::new(path, line, source, &tag, PinKind::Pin);
            if let Some(release) = parts.release {
                pin.release = Some(release);
            } else {
                pin.unresolved = Some(format!("\"{tag}\" does not name a Go release line"));
            }
            Some(pin)
        }
    }
}

fn workflow_pins(path: &str, contents: &str) -> Vec<RuntimePin> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(jobs) = map_node(&document.contents, "jobs").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let mut pins = Vec::new();
    for job in jobs.map_entries().unwrap_or(&[]) {
        if !job.value.is_map() {
            continue;
        }
        let matrix = map_node(&job.value, "strategy")
            .filter(|node| node.is_map())
            .and_then(|node| map_node(node, "matrix"));
        let Some(steps) = map_node(&job.value, "steps").filter(|node| node.is_seq()) else {
            continue;
        };
        for step in steps.seq_items().unwrap_or(&[]) {
            if !step.is_map() {
                continue;
            }
            let Some(uses) = map_node(step, "uses").and_then(|node| match node.scalar()? {
                crate::port::detectors::github_actions_matrix::Scalar {
                    value: ScalarValue::String(text),
                    ..
                } => Some(text.as_str()),
                _ => None,
            }) else {
                continue;
            };
            if !SETUP_GO.is_match(uses) {
                continue;
            }
            let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
                continue;
            };
            pins.extend(go_version_pins(
                path,
                map_node(inputs, "go-version"),
                matrix,
            ));
            pins.extend(go_version_file_pins(
                path,
                map_node(inputs, "go-version-file"),
            ));
        }
    }
    pins
}

fn go_version_pins(path: &str, version: Option<&Node>, matrix: Option<&Node>) -> Vec<RuntimePin> {
    let Some(version) = version.filter(|node| node.is_scalar()) else {
        return Vec::new();
    };
    let key = match version.scalar() {
        Some(crate::port::detectors::github_actions_matrix::Scalar {
            value: ScalarValue::String(text),
            ..
        }) => MATRIX_REFERENCE
            .captures(js_trim(text))
            .and_then(|captures| captures.get(1))
            .map(|m| m.as_str().to_owned()),
        _ => None,
    };
    let list = key.as_deref().and_then(|key| {
        matrix
            .filter(|node| node.is_map())
            .and_then(|node| map_node(node, key))
    });
    if let Some(list) = list.filter(|node| node.is_seq()) {
        let key = key.unwrap_or_default();
        let group = format!("{path}:matrix:{key}@{}", list.line);
        let mut pins = Vec::new();
        for item in list.seq_items().unwrap_or(&[]) {
            let Some(value) = node_text(item) else {
                continue;
            };
            if value.is_empty() {
                continue;
            }
            let mut pin = version_pin(
                path,
                item.line,
                "actions/setup-go matrix",
                &value,
                PinKind::Pin,
            );
            pin.group = Some(group.clone());
            pins.push(pin);
        }
        return pins;
    }
    let Some(value) = node_text(version) else {
        return Vec::new();
    };
    vec![version_pin(
        path,
        version.line,
        "actions/setup-go go-version",
        &value,
        PinKind::Pin,
    )]
}

fn go_version_file_pins(path: &str, version_file: Option<&Node>) -> Vec<RuntimePin> {
    let Some(node) = version_file.filter(|node| node.is_scalar()) else {
        return Vec::new();
    };
    let Some(value) = node_text(node) else {
        return Vec::new();
    };
    if value.is_empty() {
        return Vec::new();
    }
    let mut pin = RuntimePin::new(
        path,
        node.line,
        "actions/setup-go go-version-file",
        &value,
        PinKind::Pin,
    );
    pin.unresolved = Some(format!(
        "the version comes from {value}, which this report reads separately"
    ));
    vec![pin]
}

fn azure_container_images(contents: &str) -> Vec<(String, usize)> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let mut images = Vec::new();
    fn add(node: Option<&Node>, images: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        if let Some(scalar) = node.scalar() {
            if let ScalarValue::String(value) = &scalar.value {
                images.push((value.clone(), node.line));
            }
        } else if node.is_map() {
            add(map_node(node, "image"), images);
        }
    }
    fn jobs(node: Option<&Node>, images: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        let Some(items) = node.seq_items() else {
            return;
        };
        for job in items {
            if job.is_map() {
                add(map_node(job, "container"), images);
            }
        }
    }
    let root = &document.contents;
    add(map_node(root, "container"), &mut images);
    jobs(map_node(root, "jobs"), &mut images);
    if let Some(stages) = map_node(root, "stages")
        && let Some(items) = stages.seq_items()
    {
        for stage in items {
            if stage.is_map() {
                jobs(map_node(stage, "jobs"), &mut images);
            }
        }
    }
    images
}

fn version_file_pins(path: &str, contents: &str) -> Vec<RuntimePin> {
    let stripped = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    for (index, raw) in split_crlf_lines(stripped).into_iter().enumerate() {
        let value = js_trim(match raw.find('#') {
            Some(hash) => &raw[..hash],
            None => raw,
        });
        if value.is_empty() {
            continue;
        }
        return vec![version_pin(
            path,
            index + 1,
            ".go-version",
            value,
            PinKind::Pin,
        )];
    }
    Vec::new()
}

fn tool_versions_pins(path: &str, contents: &str) -> Vec<RuntimePin> {
    for (index, raw) in split_crlf_lines(contents).into_iter().enumerate() {
        let text = js_trim(match raw.find('#') {
            Some(hash) => &raw[..hash],
            None => raw,
        });
        let fields: Vec<&str> = if text.is_empty() {
            vec![""]
        } else {
            text.split(js_is_whitespace)
                .filter(|f| !f.is_empty())
                .collect()
        };
        if fields.first().copied() != Some("golang") {
            continue;
        }
        let Some(value) = fields.get(1).copied() else {
            let mut pin =
                RuntimePin::new(path, index + 1, ".tool-versions", "golang", PinKind::Pin);
            pin.unresolved = Some("the golang entry has no version".to_owned());
            return vec![pin];
        };
        if SOURCE_PREFIX.is_match(value) {
            let mut pin = RuntimePin::new(path, index + 1, ".tool-versions", value, PinKind::Pin);
            pin.unresolved = Some(format!("\"{value}\" names a source, not a release"));
            return vec![pin];
        }
        return vec![version_pin(
            path,
            index + 1,
            ".tool-versions",
            value,
            PinKind::Pin,
        )];
    }
    Vec::new()
}

fn declaration_pins(path: &str, source: &str, declarations: Vec<Value>) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in declarations {
        let kind = declaration
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        if kind == "require" {
            continue;
        }
        let line = crate::port::drift::types::json_line(&declaration);
        let value = crate::port::drift::types::json_str(&declaration, "value");
        if kind == "toolchain" {
            pins.push(version_pin(
                path,
                line,
                &format!("{source} toolchain"),
                value,
                PinKind::Pin,
            ));
        } else {
            pins.push(version_pin(
                path,
                line,
                &format!("{source} go"),
                value,
                PinKind::Floor,
            ));
        }
    }
    pins
}

fn dockerfile_pins(path: &str, contents: &str, absolute: &str) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in parse_dockerfile(contents) {
        if let DockerfileDeclaration::Image { value, line } = declaration
            && let Some(pin) = image_pin(
                path,
                line,
                &format!("{} FROM", path_basename(absolute)),
                &value,
            )
        {
            pins.push(pin);
        }
    }
    for image in arg_images(contents, &["golang".to_owned()]) {
        let tag = match image.value.rfind(':') {
            Some(index) => image.value[index + 1..].to_owned(),
            None => image.value.clone(),
        };
        let parts = release_from_docker_tag(&tag);
        let source = format!("{} ARG", path_basename(absolute));
        let mut pin = RuntimePin::new(path, image.line, &source, &image.value, PinKind::Pin);
        if let Some(release) = parts.release {
            pin.release = Some(release);
        } else {
            pin.unresolved = Some(format!("\"{tag}\" does not name a Go release line"));
        }
        pins.push(pin);
    }
    pins
}

fn collect_pins_for_kind(
    kind: &str,
    path: &str,
    contents: &str,
    absolute: &str,
) -> CoreResult<Vec<RuntimePin>> {
    match kind {
        "go-mod" => Ok(declaration_pins(path, "go.mod", parse_go_mod(contents)?)),
        "go-work" => Ok(declaration_pins(path, "go.work", parse_go_work(contents)?)),
        "go-version" => Ok(version_file_pins(path, contents)),
        "tool-versions" => Ok(tool_versions_pins(path, contents)),
        "dockerfile" => Ok(dockerfile_pins(path, contents, absolute)),
        "workflow" => Ok(workflow_pins(path, contents)),
        "gitlab" => {
            let items: Vec<(String, usize)> = gitlab_references(contents)
                .into_iter()
                .map(|item| (item.value, item.line))
                .collect();
            Ok(items
                .iter()
                .filter_map(|(value, line)| image_pin(path, *line, "GitLab CI image", value))
                .collect())
        }
        "circleci" => {
            let parsed = parse_circleci(contents);
            let mut items: Vec<(String, usize)> = parsed
                .declarations
                .into_iter()
                .map(|item| (item.value, item.line))
                .collect();
            items.extend(
                parsed
                    .unclassified
                    .into_iter()
                    .map(|item| (item.value, item.line)),
            );
            Ok(items
                .iter()
                .filter_map(|(value, line)| image_pin(path, *line, "CircleCI image", value))
                .collect())
        }
        "azure" => Ok(azure_container_images(contents)
            .iter()
            .filter_map(|(value, line)| image_pin(path, *line, "Azure Pipelines container", value))
            .collect()),
        _ => Ok(Vec::new()),
    }
}

fn align_toolchain_line(line_text: &str, version: &str) -> Option<String> {
    let found = ALIGN_TOOLCHAIN.captures(line_text)?;
    Some(format!(
        "{}go{}{}",
        found.get(1)?.as_str(),
        version,
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_go_version_line(line_text: &str, version: &str) -> Option<String> {
    let found = ALIGN_GO_VERSION.captures(line_text)?;
    Some(format!(
        "{}{version}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_tool_versions_line(line_text: &str, version: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    Some(format!(
        "{}{version}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_golang_from(line_text: &str, version: &str) -> Option<String> {
    let found = ALIGN_FROM.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let image_text = found.get(2)?.as_str();
    let rest = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let reference = parse_image_ref(image_text)?;
    if reference.digest.is_some()
        || reference.registry != "docker.io"
        || reference.repository != "library/golang"
        || reference.tag.is_none()
    {
        return None;
    }
    let parts = release_from_docker_tag(reference.tag.as_deref().unwrap_or(""));
    parts.release?;
    Some(format!("{prefix}golang:{version}{}{rest}", parts.variant))
}

fn align_setup_go_line(line_text: &str, version: &str) -> Option<String> {
    let found = ALIGN_SETUP_GO.captures(line_text)?;
    Some(format!(
        "{}{}{}{}{}",
        found.get(1)?.as_str(),
        found.get(2)?.as_str(),
        version,
        found.get(4)?.as_str(),
        found.get(5).map(|m| m.as_str()).unwrap_or("")
    ))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind != PinKind::Pin {
        return None;
    }
    let trimmed_release = js_trim(release);
    let version = trimmed_release
        .strip_prefix("go")
        .unwrap_or(trimmed_release)
        .to_owned();
    if !GO_VERSION.is_match(&version) {
        return None;
    }
    if pin.source == "go.mod toolchain" || pin.source == "go.work toolchain" {
        align_toolchain_line(line_text, &version)
    } else if pin.source == ".go-version" {
        align_go_version_line(line_text, &version)
    } else if pin.source == ".tool-versions" {
        align_tool_versions_line(line_text, &version)
    } else if pin.source.ends_with(" FROM") {
        align_golang_from(line_text, &version)
    } else if pin.source == "actions/setup-go go-version" {
        align_setup_go_line(line_text, &version)
    } else {
        None
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for (kind, file) in walk_files(root, SKIPPED_DIRECTORIES, &file_kind) {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        pins.extend(collect_pins_for_kind(kind, &path, &contents, &file)?);
    }
    Ok(pins)
}

pub const GO_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "go",
    collect,
    align: Some(align),
};

pub fn go_drift_collector() -> DriftCollector {
    GO_DRIFT_COLLECTOR
}

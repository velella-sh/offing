//! Port of `src/drift/terraform.ts`.

use std::sync::LazyLock;

use regex::Regex;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::terraform::parse_terraform::parse_terraform_file;
use crate::port::detectors::terraform::parse_version_files::{
    parse_terraform_version_file, parse_tool_versions_terraform,
};
use crate::port::drift::types::{
    DriftCollector, PinKind, RuntimePin, js_is_whitespace, js_trim, json_line, json_str, map_node,
    node_text, parse_image_ref, path_basename, posix_dirname, read_text_optional, split_crlf_lines,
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
    ".terraform",
];
const TERRAFORM_IMAGE: &str = "hashicorp/terraform";
const REQUIRED_SOURCE: &str = "terraform required_version";
const SETUP_TERRAFORM_SOURCE: &str = "hashicorp/setup-terraform terraform_version";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.ya?ml$").expect("workflow"));
static SETUP_TERRAFORM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^hashicorp/setup-terraform@").expect("setup terraform"));
static RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+)\.(\d+)(?:\.\d+)?$").expect("release"));
static DOCKER_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+)\.(\d+)(?:\.\d+)?([-+].*)?$").expect("docker tag"));
static CONSTRAINT_PART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(>=|>|<=|<|!=|=|~>)?\s*(\d+\.\d+(?:\.\d+)?(?:-[0-9A-Za-z.-]+)?)$")
        .expect("constraint part")
});
static ALIGN_RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+)\.(\d+)(?:\.(\d+))?$").expect("align release"));
static ALIGN_VERSION_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)(\S+)(\s*(?:#.*)?)$").expect("align version file"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\s*terraform\s+)(\S+)(\s*(?:#.*)?)$").expect("align tool versions")
});
static ALIGN_SETUP_TERRAFORM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(\s*(?:-\s+)?terraform_version:\s*)(["']?)([^"'\s#]+)(["']?)(.*)$"#)
        .expect("align setup terraform")
});
static ALIGN_FROM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$").expect("align from"));
static EXACT_REQUIRED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(=\s*)?(\d+\.\d+(?:\.\d+)?)$").expect("exact required"));

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    if name == ".terraform-version" {
        Some("terraform-version")
    } else if name == ".tool-versions" {
        Some("tool-versions")
    } else if name.ends_with(".tf") {
        Some("tf")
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
    let captures = RELEASE.captures(js_trim(value))?;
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

fn newer_release<'a>(a: &'a str, b: &'a str) -> &'a str {
    let mut a_parts = a.split('.');
    let a_major = a_parts.next().unwrap_or("0");
    let a_minor = a_parts.next().unwrap_or("0");
    let mut b_parts = b.split('.');
    let b_major = b_parts.next().unwrap_or("0");
    let b_minor = b_parts.next().unwrap_or("0");
    if a_major != b_major {
        let left = a_major.parse::<f64>().unwrap_or(f64::NAN);
        let right = b_major.parse::<f64>().unwrap_or(f64::NAN);
        return if left > right { a } else { b };
    }
    let left = a_minor.parse::<f64>().unwrap_or(f64::NAN);
    let right = b_minor.parse::<f64>().unwrap_or(f64::NAN);
    if left >= right { a } else { b }
}

fn version_pin(
    path: &str,
    scope: &str,
    line: usize,
    source: &str,
    raw: &str,
    kind: PinKind,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    pin.scope = Some(scope.to_owned());
    if let Some(release) = release_from_version(raw) {
        pin.release = Some(release);
    } else {
        pin.unresolved = Some(format!("\"{raw}\" is not a Terraform release line"));
    }
    pin
}

fn terraform_image_tag(value: &str) -> Option<Option<String>> {
    if let Some(reference) = parse_image_ref(value) {
        if reference.registry != "docker.io" || reference.repository != TERRAFORM_IMAGE {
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
    if repository != TERRAFORM_IMAGE {
        return None;
    }
    Some(if colon > slash {
        Some(without_digest[colon as usize + 1..].to_owned())
    } else {
        None
    })
}

fn image_pin(path: &str, line: usize, source: &str, value: &str) -> Option<RuntimePin> {
    let tag = terraform_image_tag(value)?;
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
                pin.unresolved = Some(format!("\"{tag}\" does not name a Terraform release line"));
            }
            Some(pin)
        }
    }
}

struct ConstraintPart {
    operator: String,
    version: String,
}

fn constraint_parts(value: &str) -> Option<Vec<ConstraintPart>> {
    let mut parts = Vec::new();
    for part in value.split(',') {
        let captures = CONSTRAINT_PART.captures(js_trim(part))?;
        parts.push(ConstraintPart {
            operator: captures.get(1).map(|m| m.as_str()).unwrap_or("").to_owned(),
            version: captures.get(2)?.as_str().to_owned(),
        });
    }
    if parts.is_empty() { None } else { Some(parts) }
}

#[allow(clippy::too_many_arguments)]
fn constraint_pin(
    path: &str,
    scope: &str,
    line: usize,
    raw: &str,
    kind: PinKind,
    release: Option<String>,
    unresolved: Option<String>,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, REQUIRED_SOURCE, raw, kind);
    pin.scope = Some(scope.to_owned());
    pin.release = release;
    pin.unresolved = unresolved;
    pin
}

fn selects_one_line(part: &ConstraintPart) -> bool {
    if part.operator == "~>" {
        return Regex::new(r"^\d+\.\d+\.\d+$")
            .map(|regex| regex.is_match(&part.version))
            .unwrap_or(false);
    }
    (part.operator.is_empty() || part.operator == "=") && RELEASE.is_match(&part.version)
}

fn single_constraint_pin(
    path: &str,
    scope: &str,
    line: usize,
    value: &str,
    parts: &[ConstraintPart],
) -> Option<RuntimePin> {
    if parts.len() != 1 {
        return None;
    }
    let part = parts.first()?;
    if !selects_one_line(part) {
        return None;
    }
    Some(match release_from_version(&part.version) {
        Some(release) => {
            constraint_pin(path, scope, line, value, PinKind::Pin, Some(release), None)
        }
        None => constraint_pin(
            path,
            scope,
            line,
            value,
            PinKind::Pin,
            None,
            Some(format!(
                "\"{}\" is not a Terraform release line",
                part.version
            )),
        ),
    })
}

fn greatest_lower_bound(parts: &[ConstraintPart]) -> Option<String> {
    let mut floor: Option<String> = None;
    for part in parts {
        if part.operator != ">=" && part.operator != ">" && part.operator != "~>" {
            continue;
        }
        if let Some(release) = release_from_version(&part.version)
            && (floor.is_none()
                || newer_release(&release, floor.as_deref().unwrap_or("")) == release.as_str())
        {
            floor = Some(release);
        }
    }
    floor
}

fn required_version_pin(path: &str, scope: &str, line: usize, value: &str) -> RuntimePin {
    let Some(parts) = constraint_parts(value) else {
        return constraint_pin(
            path,
            scope,
            line,
            value,
            PinKind::Floor,
            None,
            Some(format!("\"{value}\" is not a Terraform version constraint")),
        );
    };
    if let Some(single) = single_constraint_pin(path, scope, line, value, &parts) {
        return single;
    }
    match greatest_lower_bound(&parts) {
        Some(floor) => constraint_pin(path, scope, line, value, PinKind::Floor, Some(floor), None),
        None => constraint_pin(
            path,
            scope,
            line,
            value,
            PinKind::Floor,
            None,
            Some(format!("\"{value}\" states no minimum version")),
        ),
    }
}

fn container_image_pin(path: &str, node: Option<&Node>) -> Vec<RuntimePin> {
    let Some(node) = node else {
        return Vec::new();
    };
    let entry = if node.is_map() {
        map_node(node, "image")
    } else {
        Some(node)
    };
    let Some(entry) = entry else {
        return Vec::new();
    };
    let Some(value) = node_text(entry) else {
        return Vec::new();
    };
    image_pin(path, entry.line, "GitHub Actions container", &value)
        .into_iter()
        .collect()
}

fn job_pins(path: &str, jobs: &Node) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for job in jobs.map_entries().unwrap_or(&[]) {
        if !job.value.is_map() {
            continue;
        }
        pins.extend(container_image_pin(path, map_node(&job.value, "container")));
        if let Some(services) = map_node(&job.value, "services").filter(|node| node.is_map()) {
            for service in services.map_entries().unwrap_or(&[]) {
                pins.extend(container_image_pin(path, Some(&service.value)));
            }
        }
        if let Some(steps) = map_node(&job.value, "steps").filter(|node| node.is_seq()) {
            for step in steps.seq_items().unwrap_or(&[]) {
                pins.extend(setup_terraform_pins(path, step));
            }
        }
    }
    pins
}

fn setup_terraform_pins(path: &str, step: &Node) -> Vec<RuntimePin> {
    if !step.is_map() {
        return Vec::new();
    }
    let Some(uses) = map_node(step, "uses").and_then(|node| match node.scalar()? {
        crate::port::detectors::github_actions_matrix::Scalar {
            value: ScalarValue::String(text),
            ..
        } => Some(text.as_str()),
        _ => None,
    }) else {
        return Vec::new();
    };
    if !SETUP_TERRAFORM.is_match(uses) {
        return Vec::new();
    }
    let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let Some(version) = map_node(inputs, "terraform_version") else {
        return Vec::new();
    };
    let Some(value) = node_text(version) else {
        return Vec::new();
    };
    if value.is_empty() {
        return Vec::new();
    }
    let mut pin = RuntimePin::new(
        path,
        version.line,
        SETUP_TERRAFORM_SOURCE,
        &value,
        PinKind::Pin,
    );
    if let Some(release) = release_from_version(&value) {
        pin.release = Some(release);
    } else {
        pin.unresolved = Some(format!("\"{value}\" is not a Terraform release line"));
    }
    vec![pin]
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
    job_pins(path, jobs)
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

fn first_entry(contents: &str) -> Option<(String, usize)> {
    let stripped = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    for (index, raw) in split_crlf_lines(stripped).into_iter().enumerate() {
        let text = js_trim(match raw.find('#') {
            Some(hash) => &raw[..hash],
            None => raw,
        });
        if !text.is_empty() {
            return Some((text.to_owned(), index + 1));
        }
    }
    None
}

fn terraform_version_file_pins(
    path: &str,
    scope: &str,
    contents: &str,
) -> CoreResult<Vec<RuntimePin>> {
    let declarations = parse_terraform_version_file(contents)?;
    if !declarations.is_empty() {
        return Ok(declarations
            .iter()
            .map(|declaration| {
                version_pin(
                    path,
                    scope,
                    json_line(declaration),
                    ".terraform-version",
                    json_str(declaration, "value"),
                    PinKind::Pin,
                )
            })
            .collect());
    }
    let Some((text, line)) = first_entry(contents) else {
        return Ok(Vec::new());
    };
    let stripped = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let entries = split_crlf_lines(stripped)
        .into_iter()
        .filter(|raw| {
            let value = match raw.find('#') {
                Some(hash) => &raw[..hash],
                None => raw,
            };
            !js_trim(value).is_empty()
        })
        .count();
    let mut pin = RuntimePin::new(path, line, ".terraform-version", &text, PinKind::Pin);
    pin.scope = Some(scope.to_owned());
    pin.unresolved = Some(if entries > 1 {
        "the file states more than one version".to_owned()
    } else {
        format!("\"{text}\" is not a concrete Terraform version")
    });
    Ok(vec![pin])
}

fn tool_versions_pins(path: &str, scope: &str, contents: &str) -> CoreResult<Vec<RuntimePin>> {
    let declarations = parse_tool_versions_terraform(contents)?;
    if !declarations.is_empty() {
        return Ok(declarations
            .iter()
            .map(|declaration| {
                version_pin(
                    path,
                    scope,
                    json_line(declaration),
                    ".tool-versions",
                    json_str(declaration, "value"),
                    PinKind::Pin,
                )
            })
            .collect());
    }
    for (index, raw) in split_crlf_lines(contents).into_iter().enumerate() {
        let stripped = match raw.find('#') {
            Some(hash) => &raw[..hash],
            None => raw,
        };
        let text = js_trim(stripped);
        let fields: Vec<&str> = if text.is_empty() {
            vec![""]
        } else {
            text.split(js_is_whitespace)
                .filter(|f| !f.is_empty())
                .collect()
        };
        if fields.first().copied() != Some("terraform") {
            continue;
        }
        let value = fields.get(1).copied();
        let mut pin = RuntimePin::new(
            path,
            index + 1,
            ".tool-versions",
            value.unwrap_or("terraform"),
            PinKind::Pin,
        );
        pin.scope = Some(scope.to_owned());
        pin.unresolved = Some(match value {
            None => "the terraform entry has no version".to_owned(),
            Some(value) => format!("\"{value}\" is not a concrete Terraform version"),
        });
        return Ok(vec![pin]);
    }
    Ok(Vec::new())
}

fn tf_pins(path: &str, scope: &str, contents: &str) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in parse_terraform_file(contents) {
        if declaration.kind != "required_version" {
            continue;
        }
        pins.push(required_version_pin(
            path,
            scope,
            declaration.line,
            &declaration.value,
        ));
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
    pins
}

fn image_pins(path: &str, source: &str, items: &[(String, usize)]) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for (value, line) in items {
        if let Some(pin) = image_pin(path, *line, source, value) {
            pins.push(pin);
        }
    }
    pins
}

fn align_version_file(_pin: &RuntimePin, line_text: &str, full: &str) -> Option<String> {
    let found = ALIGN_VERSION_FILE.captures(line_text)?;
    Some(format!(
        "{}{full}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_tool_versions(line_text: &str, full: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    Some(format!(
        "{}{full}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_setup_terraform(line_text: &str, full: &str) -> Option<String> {
    let found = ALIGN_SETUP_TERRAFORM.captures(line_text)?;
    Some(format!(
        "{}{}{}{}{}",
        found.get(1)?.as_str(),
        found.get(2)?.as_str(),
        full,
        found.get(4)?.as_str(),
        found.get(5).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_from_line(line_text: &str, full: &str) -> Option<String> {
    let found = ALIGN_FROM.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let image_text = found.get(2)?.as_str();
    let rest = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let reference = parse_image_ref(image_text)?;
    if reference.digest.is_some()
        || reference.registry != "docker.io"
        || reference.repository != TERRAFORM_IMAGE
        || reference.tag.is_none()
    {
        return None;
    }
    let parts = release_from_docker_tag(reference.tag.as_deref().unwrap_or(""));
    parts.release?;
    Some(format!(
        "{prefix}{TERRAFORM_IMAGE}:{full}{}{rest}",
        parts.variant
    ))
}

fn align_required_version(pin: &RuntimePin, line_text: &str, full: &str) -> Option<String> {
    let exact = EXACT_REQUIRED.captures(js_trim(&pin.raw))?;
    if !line_text.contains(&pin.raw) {
        return None;
    }
    let replacement = if exact.get(1).is_some() {
        format!("= {full}")
    } else {
        full.to_owned()
    };
    Some(line_text.replacen(&pin.raw, &replacement, 1))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind != PinKind::Pin {
        return None;
    }
    let trimmed_release = js_trim(release);
    let target = ALIGN_RELEASE.captures(trimmed_release)?;
    let full = if target.get(3).is_none() {
        format!("{}.{}.0", target.get(1)?.as_str(), target.get(2)?.as_str())
    } else {
        trimmed_release.to_owned()
    };
    match pin.source.as_str() {
        ".terraform-version" => align_version_file(pin, line_text, &full),
        ".tool-versions" => align_tool_versions(line_text, &full),
        SETUP_TERRAFORM_SOURCE => align_setup_terraform(line_text, &full),
        source if source.ends_with(" FROM") => align_from_line(line_text, &full),
        REQUIRED_SOURCE => align_required_version(pin, line_text, &full),
        _ => None,
    }
}

fn scope_of(root: &str, path: &str) -> CoreResult<String> {
    let directory = relative_posix(root, &posix_dirname(path))?;
    Ok(if directory.is_empty() {
        ".".to_owned()
    } else {
        directory
    })
}

fn collect_pins_for_kind(
    kind: &str,
    path: &str,
    scope: &str,
    contents: &str,
    absolute: &str,
) -> CoreResult<Vec<RuntimePin>> {
    match kind {
        "terraform-version" => terraform_version_file_pins(path, scope, contents),
        "tool-versions" => tool_versions_pins(path, scope, contents),
        "tf" => Ok(tf_pins(path, scope, contents)),
        "dockerfile" => Ok(dockerfile_pins(path, contents, absolute)),
        "workflow" => Ok(workflow_pins(path, contents)),
        "gitlab" => {
            let items: Vec<(String, usize)> = gitlab_references(contents)
                .into_iter()
                .map(|item| (item.value, item.line))
                .collect();
            Ok(image_pins(path, "GitLab CI image", &items))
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
            Ok(image_pins(path, "CircleCI image", &items))
        }
        "azure" => Ok(image_pins(
            path,
            "Azure Pipelines container",
            &azure_container_images(contents),
        )),
        _ => Ok(Vec::new()),
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for (kind, file) in walk_files(root, SKIPPED_DIRECTORIES, &file_kind) {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        let scope = scope_of(root, &file)?;
        pins.extend(collect_pins_for_kind(
            kind, &path, &scope, &contents, &file,
        )?);
    }
    Ok(pins)
}

pub const TERRAFORM_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "terraform",
    collect,
    align: Some(align),
};

pub fn terraform_collector() -> DriftCollector {
    TERRAFORM_COLLECTOR
}

//! Port of `src/drift/rust.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::rust::parse_cargo_toml::parse_cargo_toml;
use crate::port::detectors::rust::parse_rust_toolchain::parse_rust_toolchain;
use crate::port::drift::types::{
    DriftCollector, PinKind, RuntimePin, dockerfile_declarations, js_fancy_regex, js_is_whitespace,
    js_regex, js_trim, json_line, json_str, map_node, native_parent_basename, node_text,
    parse_image_ref, path_basename, read_text_optional, split_crlf_lines, walk_files,
    yaml_document,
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
const IMAGE_SOURCES: &[&str] = &[
    "GitLab CI image",
    "CircleCI image",
    "Azure Pipelines container",
    "GitHub Actions container",
    "GitHub Actions service image",
];

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.ya?ml$").expect("workflow"));
static DTOLNAY: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^dtolnay/rust-toolchain(?:@(.+))?$").expect("dtolnay"));
static ACTIONS_RS: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^actions-rs/toolchain@").expect("actions-rs"));
static RUST_RELEASE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^1\.(\d+)(?:\.\d+)?([-+][A-Za-z0-9_.+-]+)?$").expect("release"));
static MOVING_CHANNEL: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(?:stable|beta|nightly)(?:-|$)").expect("channel"));
static SOURCE_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(?:ref|path):").expect("source prefix"));
static DOCKER_ENV: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*channel\s*=").expect("channel line"));
static ALIGN_IMAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r#"(\brust:)([^\s"']+)"#).expect("align image"));
static ALIGN_CHANNEL: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*channel\s*=\s*)(["'])([^"']*)\2(.*)$"#).expect("align channel")
});
static ALIGN_TOOLCHAIN_FILE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*)(\S+)(\s*(?:#.*)?)$").expect("align toolchain file"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*rust\s+)(\S+)(\s*(?:#.*)?)$").expect("align tools"));
static ALIGN_DTOLNAY: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r#"^(\s*(?:-\s*)?uses\s*:\s*["']?dtolnay/rust-toolchain@)([^\s"'#]+)(["']?(?:\s+#.*)?)$"#,
    )
    .expect("align dtolnay")
});
static ALIGN_TOOLCHAIN_INPUT: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*(?:-\s+)?toolchain\s*:\s*)(["']?)([^"'\s#]+)\2(\s*(?:#.*)?)$"#)
        .expect("align toolchain input")
});

fn file_kind_rules(name: &str, directory: &str) -> Option<&'static str> {
    if name == "rust-toolchain" || name == "rust-toolchain.toml" {
        Some("toolchain")
    } else if name == "Cargo.toml" {
        Some("cargo")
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
        && native_parent_basename(directory) == ".github"
    {
        Some("workflow")
    } else {
        None
    }
}

struct ReleaseParts {
    release: String,
    suffix: String,
}

fn release_parts(value: &str) -> Option<ReleaseParts> {
    let captures = RUST_RELEASE.captures(js_trim(value))?;
    Some(ReleaseParts {
        release: format!("1.{}", captures.get(1)?.as_str()),
        suffix: captures.get(2).map(|m| m.as_str()).unwrap_or("").to_owned(),
    })
}

fn unresolved_reason(value: &str) -> String {
    if MOVING_CHANNEL.is_match(value) {
        format!("\"{value}\" is a moving channel, not a release Offing can resolve offline")
    } else {
        format!("\"{value}\" is not a Rust release number")
    }
}

fn version_pin(path: &str, line: usize, source: &str, raw: &str, kind: PinKind) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    if let Some(parts) = release_parts(raw) {
        pin.release = Some(parts.release);
    } else {
        pin.unresolved = Some(unresolved_reason(raw));
    }
    pin
}

fn rust_image_tag(value: &str) -> Option<Option<String>> {
    if let Some(reference) = parse_image_ref(value) {
        if reference.registry != "docker.io" || reference.repository != "library/rust" {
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
    if repository != "rust"
        && repository != "library/rust"
        && repository != "docker.io/library/rust"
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
    let tag = rust_image_tag(value)?;
    match tag {
        None => Some({
            let mut pin = RuntimePin::new(path, line, source, value, PinKind::Pin);
            pin.unresolved =
                Some("the image has no tag, so it follows the latest release".to_owned());
            pin
        }),
        Some(tag) => {
            let mut pin = RuntimePin::new(path, line, source, &tag, PinKind::Pin);
            if let Some(parts) = release_parts(&tag) {
                pin.release = Some(parts.release);
            } else {
                pin.unresolved = Some(unresolved_reason(&tag));
            }
            Some(pin)
        }
    }
}

fn image_value(node: Option<&Node>) -> Option<(String, usize)> {
    let node = node?;
    if let Some(scalar) = node.scalar()
        && let ScalarValue::String(value) = &scalar.value
    {
        return Some((value.clone(), node.line));
    }
    if node.is_map() {
        return image_value(map_node(node, "image"));
    }
    None
}

fn container_image_pin(path: &str, node: Option<&Node>, source: &str) -> Vec<RuntimePin> {
    let Some((value, line)) = image_value(node) else {
        return Vec::new();
    };
    image_pin(path, line, source, &value).into_iter().collect()
}

fn dtolnay_ref_pin(path: &str, uses_node: Option<&Node>, version: Option<&str>) -> Vec<RuntimePin> {
    let (Some(version), Some(node)) = (version, uses_node) else {
        return Vec::new();
    };
    if node.scalar().is_none() {
        return Vec::new();
    }
    vec![version_pin(
        path,
        node.line,
        "dtolnay/rust-toolchain ref",
        version,
        PinKind::Pin,
    )]
}

fn toolchain_input_pins(path: &str, step: &Node, dtolnay: bool) -> Vec<RuntimePin> {
    let inputs = map_node(step, "with").filter(|node| node.is_map());
    let Some(toolchain) = inputs.and_then(|inputs| map_node(inputs, "toolchain")) else {
        return Vec::new();
    };
    let Some(value) = node_text(toolchain) else {
        return Vec::new();
    };
    if value.is_empty() {
        return Vec::new();
    }
    vec![version_pin(
        path,
        toolchain.line,
        if dtolnay {
            "dtolnay/rust-toolchain toolchain"
        } else {
            "actions-rs/toolchain toolchain"
        },
        &value,
        PinKind::Pin,
    )]
}

fn step_pins(path: &str, step: &Node) -> Vec<RuntimePin> {
    if !step.is_map() {
        return Vec::new();
    }
    let uses_node = map_node(step, "uses");
    let Some(uses) = uses_node.and_then(node_text) else {
        return Vec::new();
    };
    let dtolnay = DTOLNAY.captures(&uses);
    let mut pins = dtolnay_ref_pin(
        path,
        uses_node,
        dtolnay
            .as_ref()
            .and_then(|captures| captures.get(1))
            .map(|m| m.as_str()),
    );
    if dtolnay.is_none() && !ACTIONS_RS.is_match(&uses) {
        return pins;
    }
    pins.extend(toolchain_input_pins(path, step, dtolnay.is_some()));
    pins
}

fn job_pins(path: &str, jobs: &Node) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for job in jobs.map_entries().unwrap_or(&[]) {
        if !job.value.is_map() {
            continue;
        }
        pins.extend(container_image_pin(
            path,
            map_node(&job.value, "container"),
            "GitHub Actions container",
        ));
        if let Some(services) = map_node(&job.value, "services").filter(|node| node.is_map()) {
            for service in services.map_entries().unwrap_or(&[]) {
                pins.extend(container_image_pin(
                    path,
                    Some(&service.value),
                    "GitHub Actions service image",
                ));
            }
        }
        if let Some(steps) = map_node(&job.value, "steps").filter(|node| node.is_seq()) {
            for step in steps.seq_items().unwrap_or(&[]) {
                pins.extend(step_pins(path, step));
            }
        }
    }
    pins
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
        if fields.first().copied() != Some("rust") {
            continue;
        }
        let Some(value) = fields.get(1).copied() else {
            let mut pin = RuntimePin::new(path, index + 1, ".tool-versions", "rust", PinKind::Pin);
            pin.unresolved = Some("the rust entry has no version".to_owned());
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

fn channel(source: &str, path: &str, contents: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(parse_rust_toolchain(contents)?
        .into_iter()
        .map(|declaration| {
            version_pin(
                path,
                json_line(&declaration),
                source,
                json_str(&declaration, "value"),
                PinKind::Pin,
            )
        })
        .collect())
}

fn cargo_pins(path: &str, contents: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for declaration in parse_cargo_toml(contents)? {
        if json_str(&declaration, "kind") == "rust-version" {
            pins.push(version_pin(
                path,
                json_line(&declaration),
                "Cargo.toml rust-version",
                json_str(&declaration, "value"),
                PinKind::Floor,
            ));
        }
    }
    Ok(pins)
}

fn dockerfile_pins(path: &str, contents: &str, absolute: &str) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in dockerfile_declarations(contents) {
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

fn collect_pins_for_kind(
    kind: &str,
    path: &str,
    contents: &str,
    absolute: &str,
) -> CoreResult<Vec<RuntimePin>> {
    match kind {
        "toolchain" => {
            let source = if path_basename(absolute) == "rust-toolchain.toml" {
                "rust-toolchain.toml channel"
            } else {
                "rust-toolchain"
            };
            channel(source, path, contents)
        }
        "cargo" => cargo_pins(path, contents),
        "tool-versions" => Ok(tool_versions_pins(path, contents)),
        "dockerfile" => Ok(dockerfile_pins(path, contents, absolute)),
        "workflow" => Ok(workflow_pins(path, contents)),
        "gitlab" => Ok(image_pins(
            path,
            "GitLab CI image",
            &gitlab_references(contents)
                .into_iter()
                .map(|item| (item.value, item.line))
                .collect::<Vec<_>>(),
        )),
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

fn align_image(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_IMAGE_RE.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let image = found.get(2)?.as_str();
    if image.contains('@') {
        return None;
    }
    let whole = found.get(0)?;
    Some(format!(
        "{}{prefix}{version}{suffix}{}",
        &line_text[..whole.start()],
        &line_text[whole.end()..]
    ))
}

fn align_channel(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_CHANNEL.captures(line_text).ok().flatten()?;
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{version}{suffix}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_toolchain_file(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_TOOLCHAIN_FILE.captures(line_text)?;
    Some(format!(
        "{}{version}{suffix}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_tool_versions(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    Some(format!(
        "{}{version}{suffix}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_dtolnay_ref(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_DTOLNAY.captures(line_text)?;
    Some(format!(
        "{}{version}{suffix}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_toolchain_input(line_text: &str, version: &str, suffix: &str) -> Option<String> {
    let found = ALIGN_TOOLCHAIN_INPUT.captures(line_text).ok().flatten()?;
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{version}{suffix}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind != PinKind::Pin || pin.release.is_none() {
        return None;
    }
    let target = release_parts(release)?;
    let suffix = release_parts(&pin.raw)
        .map(|parts| parts.suffix)
        .unwrap_or_default();
    if pin.source == "rust-toolchain.toml channel"
        || (pin.source == "rust-toolchain" && DOCKER_ENV.is_match(line_text))
    {
        align_channel(line_text, &target.release, &suffix)
    } else if pin.source == "rust-toolchain" {
        align_toolchain_file(line_text, &target.release, &suffix)
    } else if pin.source == ".tool-versions" {
        align_tool_versions(line_text, &target.release, &suffix)
    } else if pin.source.ends_with(" FROM") || IMAGE_SOURCES.contains(&pin.source.as_str()) {
        align_image(line_text, &target.release, &suffix)
    } else if pin.source == "dtolnay/rust-toolchain ref" {
        align_dtolnay_ref(line_text, &target.release, &suffix)
    } else if pin.source == "dtolnay/rust-toolchain toolchain"
        || pin.source == "actions-rs/toolchain toolchain"
    {
        align_toolchain_input(line_text, &target.release, &suffix)
    } else {
        None
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    let files = walk_files(root, SKIPPED_DIRECTORIES, &file_kind_rules);
    for (kind, file) in files {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        pins.extend(collect_pins_for_kind(kind, &path, &contents, &file)?);
    }
    Ok(pins)
}

pub const RUST_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "rust",
    collect,
    align: Some(align),
};

pub fn rust_drift_collector() -> DriftCollector {
    RUST_DRIFT_COLLECTOR
}

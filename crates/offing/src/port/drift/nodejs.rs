//! Port of `src/drift/nodejs.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_devcontainer::parse_devcontainer;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::github_actions_matrix::{
    InputScope, Node, Scalar, ScalarValue, expand_matrix, job_entries, map_get, resolve_input,
};
use crate::port::detectors::github_actions_node::SetupNodeVersion;
use crate::port::drift::dockerfile_arg::arg_images;
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, RuntimePin, dockerfile_declarations, js_fancy_regex,
    js_regex, js_trim, js_trim_start, map_node, native_parent_basename, node_lts_codename,
    node_text, parse_image_ref, path_basename, read_text_optional, split_crlf_lines, walk_files,
    yaml_document,
};
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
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
const NODE_IMAGES: &[&str] = &["library/node", "cimg/node", "circleci/node"];
const DEVCONTAINER_NODE_IMAGES: &[&str] = &[
    "devcontainers/javascript-node",
    "devcontainers/typescript-node",
];
const SOURCE_NVMRC: &str = ".nvmrc";
const SOURCE_NODE_VERSION: &str = ".node-version";
const SOURCE_TOOL_VERSIONS: &str = ".tool-versions";
const SOURCE_VOLTA: &str = "package.json volta.node";
const SOURCE_ENGINES: &str = "package.json engines.node";
const SOURCE_DEV_ENGINES: &str = "package.json devEngines.runtime";
const SOURCE_DEVCONTAINER_IMAGE: &str = "devcontainer.json image";
const SOURCE_DEVCONTAINER_FEATURE: &str = "devcontainer.json node feature";
const SOURCE_SETUP_NODE: &str = "actions/setup-node node-version";
const SOURCE_SETUP_NODE_MATRIX: &str = "setup-node matrix";
const SOURCE_GITLAB: &str = "GitLab CI image";
const SOURCE_CIRCLECI: &str = "CircleCI image";
const SOURCE_AZURE: &str = "Azure Pipelines container";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile name")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.ya?ml$").expect("workflow name"));
static NODE_FEATURE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r#""(?:ghcr\.io/devcontainers/features/node(?::[^"]*)?|node)"\s*:\s*\{"#)
        .expect("node feature")
});
static NODE_FEATURE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r#""version"\s*:\s*(?:"([^"]*)"|(\d+(?:\.\d+)*))"#).expect("node feature version")
});
static CODENAME_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^lts/(.*)$").expect("lts version"));
static FLOATING_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(?:lts|latest|current|node)$").expect("floating"));
static VERSION_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^v?(\d+)(?:\.(?:\d+|[x*])){0,2}(?:[-+][0-9A-Za-z.-]+)?$").expect("node version")
});
static CODENAME_TAG: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^lts[-/]([a-z]+)((?:[-.][0-9A-Za-z_.-]+)?)$").expect("lts tag")
});
static FLOATING_TAG: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(?:lts|latest|current|node)(?:$|[-.])").expect("floating tag")
});
static TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^v?(\d+)((?:\.\d+){0,2})((?:[-+].*)?)$").expect("tag"));
static LOWER_BOUND: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?:^|[\s,|])(\^|~>|~|>=|>|=)?\s*v?(\d+)").expect("lower bound"));
static DYNAMIC_IMAGE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(?:[a-z0-9.-]+/)?(?:library/)?(?:node|cimg/node|circleci/node)(?::|@|$)")
        .expect("dynamic node image")
});
static ALIGN_IMAGE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$").expect("align image"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*nodejs\s+)(\S+)(\s*(?:#.*)?)$").expect("align tool versions"));
static ALIGN_VOLTA: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r#"^(\s*"node"\s*:\s*")([^"]*)("\s*,?\s*)$"#).expect("align volta"));
static ALIGN_SETUP_NODE: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*(?:-\s*)?node-version\s*:\s*)(["']?)([^"'#\s]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup node")
});

type NodeFileKind = &'static str;

fn file_kind(name: &str, directory: &str) -> Option<NodeFileKind> {
    if name == ".nvmrc" {
        return Some("nvmrc");
    }
    if name == ".node-version" {
        return Some("node-version");
    }
    if name == ".tool-versions" {
        return Some("tool-versions");
    }
    if name == "package.json" {
        return Some("manifest");
    }
    if DOCKERFILE_NAME.is_match(name) {
        return Some("dockerfile");
    }
    if name == "devcontainer.json" {
        return Some("devcontainer");
    }
    if name == ".gitlab-ci.yml" {
        return Some("gitlab");
    }
    if name == "azure-pipelines.yml" {
        return Some("azure");
    }
    if name == "config.yml" && path_basename(directory) == ".circleci" {
        return Some("circleci");
    }
    if WORKFLOW_NAME.is_match(name)
        && path_basename(directory) == "workflows"
        && native_parent_basename(directory) == ".github"
    {
        return Some("workflow");
    }
    None
}

fn node_files(root: &str) -> Vec<(NodeFileKind, String)> {
    walk_files(root, SKIPPED_DIRECTORIES, &file_kind)
}

struct ResolvedVersion {
    release: Option<String>,
    unresolved: Option<String>,
}

fn resolved_release(release: String) -> ResolvedVersion {
    ResolvedVersion {
        release: Some(release),
        unresolved: None,
    }
}

fn resolved_unresolved(reason: String) -> ResolvedVersion {
    ResolvedVersion {
        release: None,
        unresolved: Some(reason),
    }
}

fn resolve_version(value: &str) -> ResolvedVersion {
    let trimmed = js_trim(value);
    if trimmed.is_empty() {
        return resolved_unresolved("the value is empty".to_owned());
    }
    if let Some(found) = CODENAME_VERSION.captures(trimmed) {
        let raw_name = found.get(1).map(|m| m.as_str()).unwrap_or("");
        let name = js_trim(raw_name).to_lowercase();
        if name == "*" || name.is_empty() {
            return resolved_unresolved(format!(
                "\"{trimmed}\" selects the current LTS line, which Offing does not resolve offline"
            ));
        }
        return match node_lts_codename(&name) {
            Some(major) => resolved_release(major),
            None => resolved_unresolved(format!(
                "\"{trimmed}\" names no Node.js LTS codename Offing knows"
            )),
        };
    }
    if FLOATING_VERSION.is_match(trimmed) {
        return resolved_unresolved(format!(
            "\"{trimmed}\" is a floating alias, which Offing does not resolve offline"
        ));
    }
    match VERSION_VALUE
        .captures(trimmed)
        .and_then(|found| found.get(1))
    {
        Some(major) => resolved_release(normalize_number(major.as_str())),
        None => resolved_unresolved(format!(
            "\"{trimmed}\" is not a Node.js version Offing reads"
        )),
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

struct TagResolution {
    release: Option<String>,
    variant: Option<String>,
    unresolved: Option<String>,
}

fn resolve_tag(tag: &str) -> TagResolution {
    if let Some(found) = CODENAME_TAG.captures(tag) {
        let code_name = found.get(1).map(|m| m.as_str()).unwrap_or("");
        let suffix = found.get(2).map(|m| m.as_str()).unwrap_or("");
        return match node_lts_codename(&code_name.to_lowercase()) {
            Some(major) => TagResolution {
                release: Some(major),
                variant: Some(suffix.to_owned()),
                unresolved: None,
            },
            None => TagResolution {
                release: None,
                variant: None,
                unresolved: Some(format!(
                    "\"{tag}\" names no Node.js LTS codename Offing knows"
                )),
            },
        };
    }
    if FLOATING_TAG.is_match(tag) {
        return TagResolution {
            release: None,
            variant: None,
            unresolved: Some(format!(
                "\"{tag}\" is a floating tag, which Offing does not resolve offline"
            )),
        };
    }
    match TAG_VERSION.captures(tag) {
        Some(found) => {
            let mut result = TagResolution {
                release: Some(normalize_number(
                    found.get(1).map(|m| m.as_str()).unwrap_or("0"),
                )),
                variant: Some(String::new()),
                unresolved: None,
            };
            if let Some(variant) = found.get(3) {
                result.variant = Some(variant.as_str().to_owned());
            }
            result
        }
        None => TagResolution {
            release: None,
            variant: None,
            unresolved: Some(format!("\"{tag}\" does not name a Node.js release")),
        },
    }
}

fn release_from_devcontainer_tag(tag: &str) -> ResolvedVersion {
    let parts: Vec<&str> = tag.split('-').collect();
    let first = parts.first().copied().unwrap_or("");
    let node = if parts.len() >= 3 && !first.is_empty() && first.chars().all(|c| c.is_ascii_digit())
    {
        parts.get(1).copied().unwrap_or("")
    } else {
        first
    };
    if !node.is_empty() && node.chars().all(|c| c.is_ascii_digit()) {
        resolved_release(normalize_number(node))
    } else {
        resolved_unresolved(format!("\"{tag}\" does not name a Node.js release"))
    }
}

fn resolve_floor(range: &str) -> ResolvedVersion {
    if let Some(found) = LOWER_BOUND.captures(range) {
        return resolved_release(normalize_number(
            found.get(2).map(|m| m.as_str()).unwrap_or("0"),
        ));
    }
    resolved_unresolved(format!(
        "\"{}\" states no minimum Node.js release",
        js_trim(range)
    ))
}

fn make_pin(
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    kind: PinKind,
    resolved: ResolvedVersion,
    group: Option<&str>,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    pin.group = group.map(str::to_owned);
    if let Some(release) = resolved.release {
        pin.release = Some(release);
    } else {
        pin.unresolved = Some(
            resolved
                .unresolved
                .unwrap_or_else(|| format!("\"{raw}\" is not a Node.js version Offing reads")),
        );
    }
    pin
}

fn cut_comment(line: &str) -> &str {
    match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    }
}

fn collect_version_file(contents: &str, path: &str, source: &str, pins: &mut Vec<RuntimePin>) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let value = js_trim(cut_comment(raw_line));
        if value.is_empty() {
            continue;
        }
        pins.push(make_pin(
            path,
            index + 1,
            source,
            value,
            PinKind::Pin,
            resolve_version(value),
            None,
        ));
    }
}

fn collect_tool_versions(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let text = js_trim(cut_comment(raw_line));
        let fields: Vec<&str> = if text.is_empty() {
            vec![""]
        } else {
            text.split(|c: char| crate::port::drift::types::js_is_whitespace(c))
                .filter(|field| !field.is_empty())
                .collect()
        };
        if fields.first().copied() != Some("nodejs") {
            continue;
        }
        let values: Vec<&str> = fields[1..]
            .iter()
            .copied()
            .filter(|v| !v.is_empty())
            .collect();
        if values.is_empty() {
            let mut pin = RuntimePin::new(
                path,
                index + 1,
                SOURCE_TOOL_VERSIONS,
                "nodejs",
                PinKind::Pin,
            );
            pin.unresolved = Some("the nodejs entry has no version".to_owned());
            pins.push(pin);
            continue;
        }
        for value in values {
            pins.push(make_pin(
                path,
                index + 1,
                SOURCE_TOOL_VERSIONS,
                value,
                PinKind::Pin,
                resolve_version(value),
                None,
            ));
        }
    }
}

struct ManifestField {
    value: String,
    line: usize,
}

fn manifest_field(contents: &str, section: &str, field: &str) -> Option<ManifestField> {
    let document = yaml_document(contents)?;
    if !document.contents.is_map() {
        return None;
    }
    let group = map_node(&document.contents, section)?;
    if !group.is_map() {
        return None;
    }
    let node = map_node(group, field)?;
    let value = node_text(node)?;
    if value.is_empty() {
        return None;
    }
    let line = if node.is_scalar() { node.line } else { 1 };
    Some(ManifestField { value, line })
}

fn dev_engine_versions(contents: &str) -> Vec<ManifestField> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(dev_engines) = map_node(&document.contents, "devEngines") else {
        return Vec::new();
    };
    let runtime = if dev_engines.is_map() {
        map_node(dev_engines, "runtime")
    } else {
        None
    };
    let entries: Vec<Node> = match runtime {
        Some(node) if node.is_seq() => node.seq_items().unwrap_or(&[]).to_vec(),
        Some(node) => vec![node.clone()],
        None => Vec::new(),
    };
    let mut found = Vec::new();
    for entry in entries {
        if !entry.is_map() {
            continue;
        }
        if map_node(&entry, "name").and_then(|node| match node.scalar()? {
            Scalar {
                value: ScalarValue::String(text),
                ..
            } => Some(text.as_str()),
            _ => None,
        }) != Some("node")
        {
            continue;
        }
        let Some(node) = map_node(&entry, "version") else {
            continue;
        };
        if !node.is_scalar() {
            continue;
        }
        let Some(value) = node_text(node) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        found.push(ManifestField {
            value,
            line: node.line,
        });
    }
    found
}

fn collect_manifest(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    if let Some(volta) = manifest_field(contents, "volta", "node") {
        pins.push(make_pin(
            path,
            volta.line,
            SOURCE_VOLTA,
            &volta.value,
            PinKind::Pin,
            resolve_version(&volta.value),
            None,
        ));
    }
    if let Some(engines) = manifest_field(contents, "engines", "node") {
        pins.push(make_pin(
            path,
            engines.line,
            SOURCE_ENGINES,
            &engines.value,
            PinKind::Floor,
            resolve_floor(&engines.value),
            None,
        ));
    }
    for engine in dev_engine_versions(contents) {
        pins.push(make_pin(
            path,
            engine.line,
            SOURCE_DEV_ENGINES,
            &engine.value,
            PinKind::Floor,
            resolve_floor(&engine.value),
            None,
        ));
    }
}

fn is_node_image(reference: &ImageReference) -> bool {
    reference.registry == "docker.io" && NODE_IMAGES.contains(&reference.repository.as_str())
}

fn is_devcontainer_node_image(reference: &ImageReference) -> bool {
    reference.registry == "mcr.microsoft.com"
        && DEVCONTAINER_NODE_IMAGES.contains(&reference.repository.as_str())
}

fn image_pin(path: &str, line: usize, source: &str, value: &str) -> Option<RuntimePin> {
    let reference = parse_image_ref(value)?;
    if !is_node_image(&reference) && !is_devcontainer_node_image(&reference) {
        return None;
    }
    let Some(tag) = reference.tag.as_deref() else {
        let mut pin = RuntimePin::new(path, line, source, value, PinKind::Pin);
        pin.unresolved =
            Some("the image has no tag, so it selects the floating default".to_owned());
        return Some(pin);
    };
    let resolved = if is_devcontainer_node_image(&reference) {
        release_from_devcontainer_tag(tag)
    } else {
        let resolution = resolve_tag(tag);
        ResolvedVersion {
            release: resolution.release,
            unresolved: resolution.unresolved,
        }
    };
    Some(make_pin(
        path,
        line,
        source,
        tag,
        PinKind::Pin,
        resolved,
        None,
    ))
}

fn image_pins(
    references: &[(String, usize)],
    source: &str,
    path: &str,
    pins: &mut Vec<RuntimePin>,
) {
    for (value, line) in references {
        if let Some(pin) = image_pin(path, *line, source, value) {
            pins.push(pin);
        }
    }
}

fn collect_dockerfile(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    let name = path_basename(path);
    let source = format!("{name} FROM");
    for declaration in dockerfile_declarations(contents) {
        match declaration {
            DockerfileDeclaration::Image { value, line } => {
                if let Some(pin) = image_pin(path, line, &source, &value) {
                    pins.push(pin);
                }
            }
            DockerfileDeclaration::Dynamic { value, line } if DYNAMIC_IMAGE.is_match(&value) => {
                let mut pin = RuntimePin::new(path, line, &source, &value, PinKind::Pin);
                pin.unresolved =
                    Some("the image reference is dynamic, which Offing does not expand".to_owned());
                pins.push(pin);
            }
            _ => {}
        }
    }
    let images: Vec<String> = NODE_IMAGES
        .iter()
        .map(|name| name.replace("library/", ""))
        .collect();
    for image in arg_images(contents, &images) {
        let tag = match image.value.rfind(':') {
            Some(index) => image.value[index + 1..].to_owned(),
            None => image.value.clone(),
        };
        let resolution = resolve_tag(&tag);
        let resolved = ResolvedVersion {
            release: resolution.release,
            unresolved: resolution.unresolved,
        };
        pins.push(make_pin(
            path,
            image.line,
            &format!("{name} ARG"),
            &image.value,
            PinKind::Pin,
            resolved,
            None,
        ));
    }
}

fn line_of_offset(contents: &str, offset: usize) -> usize {
    let end = offset.min(contents.len());
    1 + contents[..end].matches('\n').count()
}

fn node_feature_versions(contents: &str) -> Vec<(String, usize)> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut versions = Vec::new();
    for found in NODE_FEATURE.find_iter(contents) {
        let open = found.end().saturating_sub(1);
        let Some(close_rel) = contents[open + 1..].find('}') else {
            continue;
        };
        let close = open + 1 + close_rel;
        let body = &contents[open + 1..close];
        let Some(version) = NODE_FEATURE_VERSION.captures(body) else {
            continue;
        };
        let raw = if let Some(quoted) = version.get(1) {
            quoted.as_str().to_owned()
        } else {
            version
                .get(2)
                .map(|capture| capture.as_str())
                .unwrap_or("")
                .to_owned()
        };
        let value = js_trim(&raw).to_owned();
        if value.is_empty() {
            continue;
        }
        let start = version.get(0).map(|capture| capture.start()).unwrap_or(0);
        versions.push((value, line_of_offset(contents, open + 1 + start)));
    }
    versions
}

fn collect_devcontainer(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    let declarations = parse_devcontainer(contents).unwrap_or_default();
    for declaration in declarations {
        if let Some(pin) = image_pin(
            path,
            declaration.line,
            SOURCE_DEVCONTAINER_IMAGE,
            &declaration.value,
        ) {
            pins.push(pin);
        }
    }
    for (value, line) in node_feature_versions(contents) {
        if value.to_lowercase() == "none" {
            let mut pin = RuntimePin::new(
                path,
                line,
                SOURCE_DEVCONTAINER_FEATURE,
                &value,
                PinKind::Pin,
            );
            pin.unresolved = Some("the feature installs no Node.js version".to_owned());
            pins.push(pin);
            continue;
        }
        pins.push(make_pin(
            path,
            line,
            SOURCE_DEVCONTAINER_FEATURE,
            &value,
            PinKind::Pin,
            resolve_version(&value),
            None,
        ));
    }
}

fn matrix_lines(contents: &str) -> HashSet<usize> {
    let mut lines = HashSet::new();
    let Some(document) = yaml_document(contents) else {
        return lines;
    };
    if !document.contents.is_map() {
        return lines;
    }
    let Some(jobs) = map_node(&document.contents, "jobs") else {
        return lines;
    };
    if !jobs.is_map() {
        return lines;
    }
    let Some(job_entries) = jobs.map_entries() else {
        return lines;
    };
    for job in job_entries {
        if !job.value.is_map() {
            continue;
        }
        let Some(strategy) = map_node(&job.value, "strategy") else {
            continue;
        };
        if !strategy.is_map() {
            continue;
        }
        let Some(matrix) = map_node(strategy, "matrix") else {
            continue;
        };
        if !matrix.is_map() {
            continue;
        }
        for item in matrix.map_entries().unwrap_or(&[]) {
            let single = [item.value.clone()];
            let entries: &[Node] = if item.value.is_seq() {
                item.value.seq_items().unwrap_or(&[])
            } else {
                &single
            };
            for entry in entries {
                if entry.is_scalar() {
                    lines.insert(entry.line);
                }
            }
        }
    }
    lines
}

fn node_scalar_string(node: &Node) -> Option<String> {
    if crate::port::detectors::kubernetes::index::yaml::is_alias_scalar(node) {
        return None;
    }
    match &node.scalar()?.value {
        ScalarValue::String(text) => Some(text.clone()),
        _ => None,
    }
}

fn node_setup_version_node(step: &Node) -> Option<Node> {
    if !step.is_map() {
        return None;
    }
    let uses = map_get(step, "uses").and_then(node_scalar_string)?;
    if !uses
        .get(.."actions/setup-node@".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("actions/setup-node@"))
    {
        return None;
    }
    let inputs = map_get(step, "with").filter(|node| node.is_map())?;
    let version = map_get(inputs, "node-version")?;
    if !version.is_scalar()
        || crate::port::detectors::kubernetes::index::yaml::is_alias_scalar(version)
    {
        return None;
    }
    Some(version.clone())
}

fn workflow_node_versions(contents: &str) -> Vec<SetupNodeVersion> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let workflow_env = map_get(&document.contents, "env").cloned();
    let mut versions = Vec::new();
    for job in job_entries(&document.contents) {
        if !job.value.is_map() {
            continue;
        }
        let Some(items) = map_get(&job.value, "steps").and_then(Node::seq_items) else {
            continue;
        };
        let expanded = expand_matrix(&document, &job.value);
        let job_env = map_get(&job.value, "env").cloned();
        for step in items {
            let Some(version) = node_setup_version_node(step) else {
                continue;
            };
            let step_env = map_get(step, "env").cloned();
            let scope = InputScope {
                document: &document,
                matrix: expanded.clone(),
                env: vec![step_env, job_env.clone(), workflow_env.clone()],
            };
            for entry in resolve_input(&scope, &version) {
                versions.push(SetupNodeVersion {
                    value: entry.value,
                    line: entry.line,
                    expression: entry.expression,
                    combinations: entry.combinations,
                });
            }
        }
    }
    versions
}

fn collect_workflow(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    let versions = workflow_node_versions(contents);
    if versions.is_empty() {
        return;
    }
    let matrix = matrix_lines(contents);
    for version in versions {
        let from_matrix = matrix.contains(&version.line);
        let resolved = if version.expression {
            resolved_unresolved(format!(
                "\"{}\" is an expression, which Offing does not evaluate",
                version.value
            ))
        } else {
            resolve_version(&version.value)
        };
        let source = if from_matrix {
            SOURCE_SETUP_NODE_MATRIX
        } else {
            SOURCE_SETUP_NODE
        };
        pins.push(make_pin(
            path,
            version.line,
            source,
            &version.value,
            PinKind::Pin,
            resolved,
            from_matrix.then_some(SOURCE_SETUP_NODE_MATRIX),
        ));
    }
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

fn align_version_file(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let value = js_trim(line_text);
    if value != pin.raw {
        return None;
    }
    let trimmed_start = js_trim_start(line_text);
    let indent = &line_text[..line_text.len() - trimmed_start.len()];
    let prefix = if pin.raw.starts_with('v') { "v" } else { "" };
    Some(format!("{indent}{prefix}{release}"))
}

fn align_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_IMAGE.captures(line_text)?;
    let prefix = found.get(1).map(|m| m.as_str()).unwrap_or("");
    let value = found.get(2).map(|m| m.as_str()).unwrap_or("");
    let suffix = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let reference = parse_image_ref(value)?;
    if reference.tag.as_deref() != Some(pin.raw.as_str())
        || reference.digest.is_some()
        || !is_node_image(&reference)
    {
        return None;
    }
    let resolution = resolve_tag(reference.tag.as_deref().unwrap_or(""));
    resolution.release?;
    let prefix_value = &value[..value.len() - reference.tag.as_deref().unwrap_or("").len()];
    Some(format!(
        "{prefix}{prefix_value}{release}{}{suffix}",
        resolution.variant.unwrap_or_default()
    ))
}

fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind == PinKind::Floor
        || release.is_empty()
        || !release.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    if pin.source == SOURCE_NVMRC || pin.source == SOURCE_NODE_VERSION {
        return align_version_file(pin, line_text, release);
    }
    if pin.source == SOURCE_TOOL_VERSIONS {
        let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
        if found.get(2)?.as_str() != pin.raw {
            return None;
        }
        return Some(format!(
            "{}{}{}",
            found.get(1)?.as_str(),
            release,
            found.get(3).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if pin.source == SOURCE_VOLTA {
        let found = ALIGN_VOLTA.captures(line_text)?;
        if found.get(2)?.as_str() != pin.raw {
            return None;
        }
        return Some(format!(
            "{}{}{}",
            found.get(1)?.as_str(),
            release,
            found.get(3).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if pin.source.ends_with(" FROM") {
        return align_image(pin, line_text, release);
    }
    if pin.source == SOURCE_SETUP_NODE {
        let found = ALIGN_SETUP_NODE.captures(line_text).ok().flatten()?;
        if found.get(3)?.as_str() != pin.raw {
            return None;
        }
        let quote = found.get(2).map(|m| m.as_str()).unwrap_or("");
        return Some(format!(
            "{}{quote}{release}{quote}{}",
            found.get(1)?.as_str(),
            found.get(4).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    None
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for (kind, file) in node_files(root) {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        match kind {
            "nvmrc" => collect_version_file(&contents, &path, SOURCE_NVMRC, &mut pins),
            "node-version" => {
                collect_version_file(&contents, &path, SOURCE_NODE_VERSION, &mut pins);
            }
            "tool-versions" => collect_tool_versions(&contents, &path, &mut pins),
            "manifest" => collect_manifest(&contents, &path, &mut pins),
            "dockerfile" => collect_dockerfile(&contents, &path, &mut pins),
            "devcontainer" => collect_devcontainer(&contents, &path, &mut pins),
            "workflow" => collect_workflow(&contents, &path, &mut pins),
            "gitlab" => {
                let references: Vec<(String, usize)> = gitlab_references(&contents)
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins(&references, SOURCE_GITLAB, &path, &mut pins);
            }
            "circleci" => {
                let parsed = parse_circleci(&contents);
                let mut references: Vec<(String, usize)> = parsed
                    .declarations
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                references.extend(
                    parsed
                        .unclassified
                        .into_iter()
                        .map(|item| (item.value, item.line)),
                );
                image_pins(&references, SOURCE_CIRCLECI, &path, &mut pins);
            }
            _ => {
                image_pins(
                    &azure_container_images(&contents),
                    SOURCE_AZURE,
                    &path,
                    &mut pins,
                );
            }
        }
    }
    Ok(pins)
}

pub const NODEJS_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "nodejs",
    collect,
    align: Some(align),
};

pub fn nodejs_drift_collector() -> DriftCollector {
    NODEJS_DRIFT_COLLECTOR
}

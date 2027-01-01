//! Port of `src/drift/dotnet.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::dotnet::msbuild_xml::{XmlElement, read_xml};
use crate::port::detectors::dotnet::parse_global_json::parse_global_json;
use crate::port::detectors::dotnet::parse_msbuild::parse_msbuild;
use crate::port::detectors::github_actions_dotnet::SetupDotnetVersion;
use crate::port::detectors::github_actions_matrix::{
    InputScope, Node, ScalarType, ScalarValue, expand_matrix, job_entries, map_get, resolve_input,
};
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, Resolved, RuntimePin, dockerfile_declarations,
    js_regex, js_trim, json_line, json_str, native_parent_basename, parse_image_ref, path_basename,
    read_text_optional, walk_files, yaml_document,
};
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;

const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "bin",
    "obj",
    "target",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const MICROSOFT_REGISTRY: &str = "mcr.microsoft.com";
const DOTNET_IMAGES: &[&str] = &[
    "dotnet/sdk",
    "dotnet/aspnet",
    "dotnet/runtime",
    "dotnet/runtime-deps",
    "dotnet/core/sdk",
    "dotnet/core/aspnet",
    "dotnet/core/runtime",
    "dotnet/core/runtime-deps",
];

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static PROJECT_FILE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.(?:cs|fs|vb)proj$").expect("project file"));
static AZURE_PIPELINES_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^azure-pipelines\.ya?ml$").expect("azure"));
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.ya?ml$").expect("workflow"));
static DOTNET_IMAGE_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)^mcr\.microsoft\.com/dotnet/(?:core/)?(?:sdk|aspnet|runtime|runtime-deps)(?::|@|$)",
    )
    .expect("dotnet image prefix")
});
static VERSION_MATCH: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^v?(\d+)(?:\.(\d+))?(?:\.(?:\d+|x|\*|\dxx))?").expect("dotnet version")
});
static TAG_MATCH: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^v?(\d+)(?:\.(\d+))?").expect("dotnet tag"));
static COREAPP: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^netcoreapp(\d+)\.(\d+)$").expect("coreapp"));
static MODERN: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^net(\d+)\.(\d+)(?:-.*)?$").expect("modern"));
static NET_FRAMEWORK: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^net4\d{1,2}(?:-.*)?$").expect("net framework"));
static OLD_NET: LazyLock<Regex> = LazyLock::new(|| js_regex(r"^net[1-3]\d?$").expect("old net"));
static RELEASE: LazyLock<Regex> = LazyLock::new(|| js_regex(r"^\d+\.\d+$").expect("release"));
static MINOR_OPEN: LazyLock<Regex> = LazyLock::new(|| js_regex(r"(?i)^[x*]$").expect("open minor"));
static ALIGN_MONIKER: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(net\d+\.\d+)((?:-.*)?)$").expect("align moniker"));
static ALIGN_NET: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^net(?:standard|coreapp)").expect("align net"));
static TARGET_FRAMEWORK: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(\s*<TargetFramework\b[^>]*>)([^<]*)(<\/TargetFramework\s*>.*)$")
        .expect("target framework")
});
static ALIGN_FROM: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)([\s\S]*)$").expect("align from")
});
static DOTNET_TAG_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\d+\.\d+(?:\.\d+)?").expect("dotnet tag prefix"));
static ALIGN_SETUP_DOTNET: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r#"^(\s*(?:-\s+)?dotnet-version\s*:\s*)(["']?)([^"'\s#]+)(["']?)(\s*(?:#.*)?)$"#)
        .expect("align setup dotnet")
});

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    if lower == "global.json" {
        Some("global-json")
    } else if lower == "directory.build.props" || PROJECT_FILE.is_match(name) {
        Some("msbuild")
    } else if DOCKERFILE_NAME.is_match(name) {
        Some("dockerfile")
    } else if name == ".gitlab-ci.yml" {
        Some("gitlab")
    } else if name == "config.yml" && path_basename(directory) == ".circleci" {
        Some("circleci")
    } else if AZURE_PIPELINES_NAME.is_match(name) {
        Some("azure")
    } else if WORKFLOW_NAME.is_match(name)
        && path_basename(directory) == "workflows"
        && native_parent_basename(directory) == ".github"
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

fn release_pair(major: &str, minor: Option<&str>) -> Resolved {
    let Some(minor) = minor else {
        return Resolved::unresolved(
            "the value names no minor version, so the release line is unknown.",
        );
    };
    if MINOR_OPEN.is_match(minor) {
        return Resolved::unresolved(
            "the value names no minor version, so the release line is unknown.",
        );
    }
    Resolved::release(format!(
        "{}.{}",
        normalize_number(major),
        normalize_number(minor)
    ))
}

fn resolve_version(value: &str) -> Resolved {
    let trimmed = js_trim(value);
    if trimmed.is_empty() {
        return Resolved::unresolved("the value is empty.");
    }
    if trimmed.contains('$') {
        return Resolved::unresolved("the value is an expression.");
    }
    let Some(captures) = VERSION_MATCH.captures(trimmed) else {
        return Resolved::unresolved(format!("\"{trimmed}\" is not a .NET version Offing reads."));
    };
    release_pair(
        captures.get(1).map(|m| m.as_str()).unwrap_or(""),
        captures.get(2).map(|m| m.as_str()),
    )
}

fn resolve_tag(tag: Option<&str>) -> Resolved {
    let Some(tag) = tag else {
        return Resolved::unresolved("the image names no tag, so it follows the latest release.");
    };
    let Some(captures) = TAG_MATCH.captures(tag) else {
        return Resolved::unresolved(format!("the tag \"{tag}\" names no .NET release line."));
    };
    release_pair(
        captures.get(1).map(|m| m.as_str()).unwrap_or(""),
        captures.get(2).map(|m| m.as_str()),
    )
}

fn resolve_target_framework(moniker: &str) -> Resolved {
    let value = js_trim(moniker).to_lowercase();
    if value.is_empty() {
        return Resolved::unresolved("the target framework is empty.");
    }
    if value.contains("$(") || value.contains('$') {
        return Resolved::unresolved(
            "the target framework is an MSBuild property, which Offing does not evaluate.",
        );
    }
    if let Some(captures) = COREAPP.captures(&value) {
        let major = captures
            .get(1)
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .unwrap_or(0.0);
        if major < 5.0 {
            return Resolved::release(value);
        }
        return Resolved::release(format!(
            "{}.{}",
            normalize_number(captures.get(1).map(|m| m.as_str()).unwrap_or("0")),
            normalize_number(captures.get(2).map(|m| m.as_str()).unwrap_or("0"))
        ));
    }
    if value.starts_with("netstandard") {
        return Resolved::unresolved(
            "netstandard is a compatibility contract that many runtimes satisfy, not a runtime to compare.",
        );
    }
    if let Some(captures) = MODERN.captures(&value) {
        let major = captures
            .get(1)
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .unwrap_or(0.0);
        if major >= 5.0 {
            return Resolved::release(format!(
                "{}.{}",
                normalize_number(captures.get(1).map(|m| m.as_str()).unwrap_or("0")),
                normalize_number(captures.get(2).map(|m| m.as_str()).unwrap_or("0"))
            ));
        }
    }
    if NET_FRAMEWORK.is_match(&value) || OLD_NET.is_match(&value) {
        return Resolved::unresolved(
            "the target is .NET Framework, which follows the Windows lifecycle and is not compared with .NET releases.",
        );
    }
    Resolved::unresolved(format!(
        "\"{}\" is not a .NET release moniker Offing reads.",
        js_trim(moniker)
    ))
}

#[allow(clippy::too_many_arguments)]
fn add_pin(
    pins: &mut Vec<RuntimePin>,
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    resolved: Resolved,
    group: Option<String>,
) {
    let mut pin = RuntimePin::new(path, line, source, raw, PinKind::Pin);
    pin.group = group;
    resolved.apply_to(&mut pin);
    pins.push(pin);
}

fn collect_global_json(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) -> CoreResult<()> {
    for declaration in parse_global_json(contents)? {
        let value = json_str(&declaration, "value");
        add_pin(
            pins,
            path,
            json_line(&declaration),
            "global.json sdk.version",
            value,
            resolve_version(value),
            None,
        );
    }
    Ok(())
}

fn walk_xml_lines(element: &XmlElement, lines: &mut HashSet<usize>) {
    if element.name.to_lowercase() == "targetframeworks" {
        lines.insert(element.line as usize);
    }
    for child in &element.children {
        walk_xml_lines(child, lines);
    }
}

fn multi_target_lines(contents: &str) -> HashSet<usize> {
    let mut lines = HashSet::new();
    let Some(root) = read_xml(contents) else {
        return lines;
    };
    walk_xml_lines(&root, &mut lines);
    lines
}

fn collect_msbuild(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    let declarations = parse_msbuild(contents);
    if declarations.targets.is_empty() {
        return;
    }
    let multi = multi_target_lines(contents);
    for target in declarations.targets {
        let grouped = multi.contains(&(target.line as usize));
        add_pin(
            pins,
            path,
            target.line as usize,
            if grouped {
                "TargetFrameworks"
            } else {
                "TargetFramework"
            },
            &target.value,
            resolve_target_framework(&target.value),
            grouped.then(|| format!("TargetFrameworks:{path}:{}", target.line)),
        );
    }
}

fn is_dotnet_image(reference: &ImageReference) -> bool {
    reference.registry == MICROSOFT_REGISTRY
        && DOTNET_IMAGES.contains(&reference.repository.as_str())
}

fn names_dotnet_image(value: &str) -> bool {
    DOTNET_IMAGE_PREFIX.is_match(value)
}

fn image_pin(pins: &mut Vec<RuntimePin>, path: &str, line: usize, source: &str, value: &str) {
    let Some(reference) = parse_image_ref(value) else {
        return;
    };
    if !is_dotnet_image(&reference) {
        return;
    }
    add_pin(
        pins,
        path,
        line,
        source,
        value,
        resolve_tag(reference.tag.as_deref()),
        None,
    );
}

fn collect_dockerfile(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    let source = format!("{} FROM", path_basename(path));
    for declaration in dockerfile_declarations(contents) {
        match declaration {
            DockerfileDeclaration::Dynamic { value, line } => {
                if names_dotnet_image(&value) {
                    add_pin(
                        pins,
                        path,
                        line,
                        &source,
                        &value,
                        Resolved::unresolved("the image reference is dynamic."),
                        None,
                    );
                }
            }
            DockerfileDeclaration::Image { value, line } => {
                image_pin(pins, path, line, &source, &value);
            }
            _ => {}
        }
    }
}

fn dotnet_scalar_string(node: &Node) -> Option<String> {
    if crate::port::detectors::kubernetes::index::yaml::is_alias_scalar(node) {
        return None;
    }
    match &node.scalar()?.value {
        ScalarValue::String(text) => Some(text.clone()),
        _ => None,
    }
}

fn is_yaml_radix_integer(text: &str) -> bool {
    let (digits, radix) =
        if let Some(rest) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            (rest, 16)
        } else if let Some(rest) = text.strip_prefix("0o").or_else(|| text.strip_prefix("0O")) {
            (rest, 8)
        } else if let Some(rest) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
            (rest, 2)
        } else {
            return false;
        };
    !digits.is_empty()
        && digits
            .chars()
            .all(|character| character.is_ascii() && character.is_digit(radix))
}

fn dotnet_entries_of(node: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    if crate::port::detectors::kubernetes::index::yaml::is_alias_scalar(node) {
        return Vec::new();
    }
    let Some(scalar) = node.scalar() else {
        return Vec::new();
    };
    let ScalarValue::String(text) = &scalar.value else {
        return Vec::new();
    };
    if scalar.scalar_type == ScalarType::Plain
        && scalar.source.is_none()
        && is_yaml_radix_integer(text)
    {
        return Vec::new();
    }
    if scalar.scalar_type == ScalarType::BlockFolded {
        return vec![SetupDotnetVersion {
            value: js_trim(text).to_owned(),
            line: node.line,
            expression: true,
            combinations: None,
            job: None,
        }];
    }
    let block = scalar.scalar_type == ScalarType::BlockLiteral;
    let mut versions = Vec::new();
    for entry in resolve_input(scope, node) {
        let combinations = entry.combinations.clone();
        for (index, raw) in entry.value.split('\n').enumerate() {
            let value = js_trim(raw).to_owned();
            if value.is_empty() {
                continue;
            }
            versions.push(SetupDotnetVersion {
                expression: value.contains("${{"),
                value,
                line: if block {
                    entry.line + 1 + index
                } else {
                    entry.line
                },
                combinations: combinations.clone(),
                job: None,
            });
        }
    }
    versions
}

fn dotnet_step_versions(step: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    if !step.is_map() {
        return Vec::new();
    }
    let Some(uses) = map_get(step, "uses").and_then(dotnet_scalar_string) else {
        return Vec::new();
    };
    if !uses
        .get(.."actions/setup-dotnet@".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("actions/setup-dotnet@"))
    {
        return Vec::new();
    }
    let Some(inputs) = map_get(step, "with").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let Some(version) = map_get(inputs, "dotnet-version") else {
        return Vec::new();
    };
    if !version.is_scalar()
        || crate::port::detectors::kubernetes::index::yaml::is_alias_scalar(version)
    {
        return Vec::new();
    }
    let mut env = Vec::with_capacity(scope.env.len() + 1);
    env.push(map_get(step, "env").cloned());
    env.extend(scope.env.iter().cloned());
    let next_scope = InputScope {
        document: scope.document,
        matrix: scope.matrix.clone(),
        env,
    };
    dotnet_entries_of(version, &next_scope)
}

fn dotnet_job_versions(job: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    let Some(steps) = map_get(job, "steps") else {
        return Vec::new();
    };
    let Some(items) = steps.seq_items() else {
        return Vec::new();
    };
    let matrix = expand_matrix(scope.document, job);
    let mut env = Vec::with_capacity(scope.env.len() + 1);
    env.push(map_get(job, "env").cloned());
    env.extend(scope.env.iter().cloned());
    let next_scope = InputScope {
        document: scope.document,
        matrix,
        env,
    };
    items
        .iter()
        .flat_map(|step| dotnet_step_versions(step, &next_scope))
        .collect()
}

fn workflow_dotnet_versions(contents: &str) -> Vec<SetupDotnetVersion> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let scope = InputScope {
        document: &document,
        matrix: None,
        env: vec![map_get(&document.contents, "env").cloned()],
    };
    let mut versions = Vec::new();
    for entry in job_entries(&document.contents) {
        if !entry.value.is_map() {
            continue;
        }
        let job = entry
            .key
            .as_ref()
            .and_then(|key| key.scalar())
            .map(|scalar| scalar.value.as_js_string());
        for mut version in dotnet_job_versions(&entry.value, &scope) {
            if let Some(job) = &job {
                version.job = Some(job.clone());
            }
            versions.push(version);
        }
    }
    versions
}

fn collect_workflow(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for version in workflow_dotnet_versions(contents) {
        let resolved = if version.expression {
            Resolved::unresolved("the value is an expression.")
        } else {
            resolve_version(&version.value)
        };
        let group = version.job.as_ref().map(|job| format!("{path}:job:{job}"));
        add_pin(
            pins,
            path,
            version.line,
            "actions/setup-dotnet dotnet-version",
            &version.value,
            resolved,
            group,
        );
    }
}

fn collect_gitlab(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for reference in gitlab_references(contents) {
        if reference.reason.as_deref() == Some("dynamic") {
            if names_dotnet_image(&reference.value) {
                add_pin(
                    pins,
                    path,
                    reference.line,
                    "GitLab CI image",
                    &reference.value,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        image_pin(
            pins,
            path,
            reference.line,
            "GitLab CI image",
            &reference.value,
        );
    }
}

fn collect_circleci(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    let parsed = parse_circleci(contents);
    let mut references: Vec<(String, usize, Option<String>)> = parsed
        .declarations
        .into_iter()
        .map(|item| (item.value, item.line, None))
        .collect();
    references.extend(
        parsed
            .unclassified
            .into_iter()
            .map(|item| (item.value, item.line, Some(item.reason))),
    );
    for (value, line, reason) in references {
        if reason.as_deref() == Some("orb-not-resolved") {
            continue;
        }
        if reason.as_deref() == Some("dynamic") {
            if names_dotnet_image(&value) {
                add_pin(
                    pins,
                    path,
                    line,
                    "CircleCI image",
                    &value,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        image_pin(pins, path, line, "CircleCI image", &value);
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
        if node.is_map() {
            add(crate::port::drift::types::map_node(node, "image"), images);
            return;
        }
        if let Some(scalar) = node.scalar()
            && let ScalarValue::String(value) = &scalar.value
        {
            images.push((value.clone(), node.line));
        }
    }
    fn add_jobs(node: Option<&Node>, images: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        let Some(items) = node.seq_items() else {
            return;
        };
        for job in items {
            if job.is_map() {
                add(
                    crate::port::drift::types::map_node(job, "container"),
                    images,
                );
            }
        }
    }
    let root = &document.contents;
    add(
        crate::port::drift::types::map_node(root, "container"),
        &mut images,
    );
    add_jobs(
        crate::port::drift::types::map_node(root, "jobs"),
        &mut images,
    );
    if let Some(stages) = crate::port::drift::types::map_node(root, "stages")
        && let Some(items) = stages.seq_items()
    {
        for stage in items {
            if stage.is_map() {
                add_jobs(
                    crate::port::drift::types::map_node(stage, "jobs"),
                    &mut images,
                );
            }
        }
    }
    let resources = crate::port::drift::types::map_node(root, "resources");
    let containers = resources
        .filter(|node| node.is_map())
        .and_then(|node| crate::port::drift::types::map_node(node, "containers"));
    if let Some(containers) = containers
        && let Some(items) = containers.seq_items()
    {
        for container in items {
            add(Some(container), &mut images);
        }
    }
    images
}

fn collect_azure(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for (value, line) in azure_container_images(contents) {
        if value.contains('$') {
            if names_dotnet_image(&value) {
                add_pin(
                    pins,
                    path,
                    line,
                    "Azure Pipelines container",
                    &value,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        image_pin(pins, path, line, "Azure Pipelines container", &value);
    }
}

fn align_moniker(current: &str, release: &str) -> Option<String> {
    let value = js_trim(current);
    if value.is_empty() || value.contains('$') {
        return None;
    }
    if let Some(captures) = ALIGN_MONIKER.captures(value) {
        let suffix = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        return Some(if RELEASE.is_match(release) {
            format!("net{release}{suffix}")
        } else {
            format!("{release}{suffix}")
        });
    }
    if ALIGN_NET.is_match(value) {
        return Some(if RELEASE.is_match(release) {
            format!("net{release}")
        } else {
            release.to_owned()
        });
    }
    None
}

fn align_global_json(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if !RELEASE.is_match(release) {
        return None;
    }
    let token = format!("\"{}\"", pin.raw);
    let index = line_text.find(&token)?;
    Some(format!(
        "{}\"{release}\"{}",
        &line_text[..index],
        &line_text[index + token.len()..]
    ))
}

fn align_target_framework(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.raw.contains('$') {
        return None;
    }
    let found = TARGET_FRAMEWORK.captures(line_text)?;
    let open = found.get(1)?.as_str();
    let current_raw = found.get(2)?.as_str();
    let close = found.get(3)?.as_str();
    let current = js_trim(current_raw);
    let next = align_moniker(current, release)?;
    if next == current {
        return None;
    }
    Some(format!(
        "{open}{}{close}",
        current_raw.replacen(current, &next, 1)
    ))
}

fn align_from_line(line_text: &str, release: &str) -> Option<String> {
    if !RELEASE.is_match(release) {
        return None;
    }
    let found = ALIGN_FROM.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let original = found.get(2)?.as_str();
    let rest = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let image = parse_image_ref(original)?;
    if !is_dotnet_image(&image) || image.digest.is_some() {
        return None;
    }
    let tag = image.tag.as_deref()?;
    let replaced = DOTNET_TAG_PREFIX.replace(tag, release).into_owned();
    if replaced == tag {
        return None;
    }
    let colon = original.rfind(':');
    let slash = original.rfind('/');
    let without_tag = match colon {
        Some(colon) if Some(colon) > slash => &original[..colon],
        _ => original,
    };
    Some(format!("{prefix}{without_tag}:{replaced}{rest}"))
}

fn align_setup_dotnet(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if !RELEASE.is_match(release) {
        return None;
    }
    let found = ALIGN_SETUP_DOTNET.captures(line_text)?;
    if found.get(3)?.as_str().contains('$') {
        return None;
    }
    Some(format!(
        "{}{}{}{}{}",
        found.get(1)?.as_str(),
        found.get(2)?.as_str(),
        release,
        found.get(4)?.as_str(),
        found.get(5).map(|m| m.as_str()).unwrap_or("")
    ))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind != PinKind::Pin || pin.release.is_none() {
        return None;
    }
    if pin.source == "global.json sdk.version" {
        align_global_json(pin, line_text, release)
    } else if pin.source == "TargetFramework" {
        align_target_framework(pin, line_text, release)
    } else if pin.source.ends_with(" FROM") {
        align_from_line(line_text, release)
    } else if pin.source == "actions/setup-dotnet dotnet-version" {
        align_setup_dotnet(pin, line_text, release)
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
        match kind {
            "global-json" => collect_global_json(&mut pins, &path, &contents)?,
            "msbuild" => collect_msbuild(&mut pins, &path, &contents),
            "dockerfile" => collect_dockerfile(&mut pins, &path, &contents),
            "workflow" => collect_workflow(&mut pins, &path, &contents),
            "gitlab" => collect_gitlab(&mut pins, &path, &contents),
            "circleci" => collect_circleci(&mut pins, &path, &contents),
            _ => collect_azure(&mut pins, &path, &contents),
        }
    }
    Ok(pins)
}

pub const DOTNET_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "dotnet",
    collect,
    align: Some(align),
};

pub fn dotnet_collector() -> DriftCollector {
    DOTNET_COLLECTOR
}

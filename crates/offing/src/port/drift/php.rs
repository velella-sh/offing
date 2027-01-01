//! Port of `src/drift/php.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::github_actions_matrix::{Node, Scalar, ScalarValue};
use crate::port::detectors::php::parse_composer_json::parse_composer_json;
use crate::port::detectors::php::parse_composer_lock::parse_composer_lock;
use crate::port::detectors::php::parse_php_runtime::{
    MAXIMUM_INPUT_BYTES, PINNED_PHP_VERSION, parse_php_version, parse_tool_versions,
};
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, Resolved, RuntimePin, dockerfile_declarations,
    js_fancy_regex, js_regex, js_trim, json_line, json_str, map_node, native_parent_basename,
    node_text, parse_image_ref, path_basename, read_text_optional, split_crlf_lines, walk_files,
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
const SOURCE_PHP_VERSION: &str = ".php-version";
const SOURCE_TOOL_VERSIONS: &str = ".tool-versions";
const SOURCE_COMPOSER_PLATFORM: &str = "composer.json config.platform.php";
const SOURCE_COMPOSER_REQUIRE: &str = "composer.json require.php";
const SOURCE_COMPOSER_LOCK: &str = "composer.lock platform.php";
const SOURCE_SETUP_PHP: &str = "GitHub Actions shivammathur/setup-php php-version";
const SOURCE_SETUP_PHP_MATRIX: &str = "setup-php matrix";
const SOURCE_GITLAB: &str = "GitLab CI image";
const SOURCE_CIRCLECI: &str = "CircleCI image";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.ya?ml$").expect("workflow"));
static SETUP_PHP: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^shivammathur/setup-php@").expect("setup php"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static PHP_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^(?:php-)?(\d+)\.(\d+)(?:\.\d+)?(?:[-+][0-9A-Za-z._-]+)?$").expect("php version")
});
static FLOOR_BOUND: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?:^|[\s,|])(?:\^|~>|~|>=|>|=)?\s*v?(\d+)(?:\.(\d+|[x*]))?").expect("floor bound")
});
static TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\d+\.\d+)(?:\.\d+)?((?:[-+].*)?)$").expect("tag version"));
static OPEN_MINOR: LazyLock<Regex> = LazyLock::new(|| js_regex(r"(?i)^[x*]$").expect("open minor"));
static ALIGN_IMAGE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$").expect("align image"));
static ALIGN_COMPOSER: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r#"("php"\s*:\s*")([^"]*)(")"#).expect("align composer"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*php\s+)([^\s#]+)(\s*(?:#.*)?)$").expect("align tools"));
static ALIGN_SETUP_PHP: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*(?:-\s*)?php-version\s*:\s*)(["']?)([^"'\s#]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup php")
});

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    if name == ".php-version" {
        Some("php-version")
    } else if name == ".tool-versions" {
        Some("tool-versions")
    } else if name == "composer.json" {
        Some("composer")
    } else if name == "composer.lock" {
        Some("composer-lock")
    } else if DOCKERFILE_NAME.is_match(name) {
        Some("dockerfile")
    } else if name == ".gitlab-ci.yml" {
        Some("gitlab")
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

fn normalize_number(digits: &str) -> String {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn release_of(value: &str) -> Option<String> {
    let captures = PHP_VERSION.captures(js_trim(value))?;
    Some(format!(
        "{}.{}",
        normalize_number(captures.get(1)?.as_str()),
        normalize_number(captures.get(2)?.as_str())
    ))
}

fn floor_release(value: &str) -> Option<String> {
    let captures = FLOOR_BOUND.captures(value)?;
    let major = normalize_number(captures.get(1)?.as_str());
    match captures.get(2).map(|m| m.as_str()) {
        Some(minor) if !OPEN_MINOR.is_match(minor) => {
            Some(format!("{major}.{}", normalize_number(minor)))
        }
        _ => Some(format!("{major}.0")),
    }
}

fn resolved_version(value: &str) -> Resolved {
    match release_of(value) {
        Some(release) => Resolved::release(release),
        None => Resolved::unresolved(format!(
            "\"{}\" is not a PHP major.minor release",
            js_trim(value)
        )),
    }
}

fn make_pin(
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    kind: PinKind,
    resolved: Resolved,
    group: Option<String>,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    pin.group = group;
    match resolved {
        Resolved::Release(release) => pin.release = Some(release),
        Resolved::Unresolved(reason) => pin.unresolved = Some(reason),
    }
    pin
}

fn collect_php_version(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) -> CoreResult<()> {
    let declarations = parse_php_version(contents)?;
    if !declarations.is_empty() {
        for declaration in declarations {
            let value = json_str(&declaration, "value");
            pins.push(make_pin(
                path,
                json_line(&declaration),
                SOURCE_PHP_VERSION,
                value,
                PinKind::Pin,
                resolved_version(value),
                None,
            ));
        }
        return Ok(());
    }
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(());
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let value = js_trim(raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        let resolved = if PINNED_PHP_VERSION.is_match(value) {
            resolved_version(value)
        } else {
            Resolved::unresolved(format!("\"{value}\" is not a PHP version Offing reads"))
        };
        pins.push(make_pin(
            path,
            index + 1,
            SOURCE_PHP_VERSION,
            value,
            PinKind::Pin,
            resolved,
            None,
        ));
    }
    Ok(())
}

fn collect_tool_versions(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) -> CoreResult<()> {
    for declaration in parse_tool_versions(contents)? {
        let value = json_str(&declaration, "value");
        pins.push(make_pin(
            path,
            json_line(&declaration),
            SOURCE_TOOL_VERSIONS,
            value,
            PinKind::Pin,
            resolved_version(value),
            None,
        ));
    }
    Ok(())
}

fn collect_composer_json(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) -> CoreResult<()> {
    for declaration in parse_composer_json(contents)? {
        let kind = json_str(&declaration, "kind");
        let value = json_str(&declaration, "value");
        let line = json_line(&declaration);
        if kind == "require-php" {
            let resolved = match floor_release(value) {
                Some(release) => Resolved::release(release),
                None => Resolved::unresolved(format!("\"{value}\" states no minimum PHP release")),
            };
            pins.push(make_pin(
                path,
                line,
                SOURCE_COMPOSER_REQUIRE,
                value,
                PinKind::Floor,
                resolved,
                None,
            ));
        } else if kind == "platform-php" {
            pins.push(make_pin(
                path,
                line,
                SOURCE_COMPOSER_PLATFORM,
                value,
                PinKind::Pin,
                resolved_version(value),
                None,
            ));
        }
    }
    Ok(())
}

fn collect_composer_lock(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) -> CoreResult<()> {
    for declaration in parse_composer_lock(contents)? {
        if json_str(&declaration, "kind") != "platform-php" {
            continue;
        }
        let value = json_str(&declaration, "value");
        let resolved = match floor_release(value) {
            Some(release) => Resolved::release(release),
            None => Resolved::unresolved(format!("\"{value}\" states no minimum PHP release")),
        };
        pins.push(make_pin(
            path,
            json_line(&declaration),
            SOURCE_COMPOSER_LOCK,
            value,
            PinKind::Floor,
            resolved,
            None,
        ));
    }
    Ok(())
}

fn is_php_image(image: &ImageReference) -> bool {
    image.registry == "docker.io"
        && (image.repository == "library/php" || image.repository == "cimg/php")
}

fn image_pin(path: &str, line: usize, source: &str, value: &str) -> Option<RuntimePin> {
    let image = parse_image_ref(value)?;
    if !is_php_image(&image) {
        return None;
    }
    let Some(tag) = image.tag.as_deref() else {
        let mut pin = RuntimePin::new(path, line, source, value, PinKind::Pin);
        pin.unresolved = Some("the image reference has no tag".to_owned());
        return Some(pin);
    };
    Some(make_pin(
        path,
        line,
        source,
        tag,
        PinKind::Pin,
        resolved_version(tag),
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
    for declaration in dockerfile_declarations(contents) {
        match declaration {
            DockerfileDeclaration::Image { value, line } => {
                if let Some(pin) = image_pin(path, line, &format!("{name} FROM"), &value) {
                    pins.push(pin);
                }
            }
            DockerfileDeclaration::Runtime {
                runtime,
                value,
                line,
            } if runtime == "php" => {
                pins.push(make_pin(
                    path,
                    line,
                    &format!("{name} RUN"),
                    &value,
                    PinKind::Pin,
                    resolved_version(&value),
                    None,
                ));
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupPhpVersion {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    pub matrix: bool,
}

fn add_setup_php_version(versions: &mut Vec<SetupPhpVersion>, node: &Node, matrix: bool) {
    let Some(value) = node_text(node) else {
        return;
    };
    if value.is_empty() {
        return;
    }
    versions.push(SetupPhpVersion {
        expression: value.contains("${{"),
        value,
        line: node.line,
        matrix,
    });
}

fn append_php_versions_of_step(
    versions: &mut Vec<SetupPhpVersion>,
    step: &Node,
    matrix: Option<&Node>,
) {
    let Some(uses) = map_node(step, "uses").and_then(|node| match node.scalar() {
        Some(Scalar {
            value: ScalarValue::String(text),
            ..
        }) => Some(text.as_str()),
        _ => None,
    }) else {
        return;
    };
    if !SETUP_PHP.is_match(uses) {
        return;
    }
    let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
        return;
    };
    let Some(version) = map_node(inputs, "php-version").filter(|node| node.is_scalar()) else {
        return;
    };
    let key = match version.scalar() {
        Some(Scalar {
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
        for item in list.seq_items().unwrap_or(&[]) {
            add_setup_php_version(versions, item, true);
        }
    } else {
        add_setup_php_version(versions, version, false);
    }
}

/// Read the `php-version` values of `shivammathur/setup-php` steps in one workflow.
pub fn setup_php_versions(contents: &str) -> Vec<SetupPhpVersion> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(jobs) = map_node(&document.contents, "jobs").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let mut versions = Vec::new();
    for job in jobs.map_entries().unwrap_or(&[]) {
        if !job.value.is_map() {
            continue;
        }
        let strategy = map_node(&job.value, "strategy");
        let matrix = strategy
            .filter(|node| node.is_map())
            .and_then(|node| map_node(node, "matrix"));
        let Some(steps) = map_node(&job.value, "steps").filter(|node| node.is_seq()) else {
            continue;
        };
        for step in steps.seq_items().unwrap_or(&[]) {
            if step.is_map() {
                append_php_versions_of_step(&mut versions, step, matrix);
            }
        }
    }
    versions
}

fn collect_workflow(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    for version in setup_php_versions(contents) {
        let source = if version.matrix {
            SOURCE_SETUP_PHP_MATRIX
        } else {
            SOURCE_SETUP_PHP
        };
        let resolved = if version.expression {
            Resolved::unresolved(format!(
                "\"{}\" is an expression, which Offing does not evaluate",
                version.value
            ))
        } else {
            resolved_version(&version.value)
        };
        pins.push(make_pin(
            path,
            version.line,
            source,
            &version.value,
            PinKind::Pin,
            resolved,
            version.matrix.then(|| SOURCE_SETUP_PHP_MATRIX.to_owned()),
        ));
    }
}

fn align_tag(tag: &str, release: &str) -> Option<String> {
    let captures = TAG_VERSION.captures(tag)?;
    Some(format!(
        "{release}{}",
        captures.get(2).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_IMAGE.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let value = found.get(2)?.as_str();
    let suffix = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let reference = parse_image_ref(value)?;
    if reference.tag.as_deref() != Some(pin.raw.as_str())
        || reference.digest.is_some()
        || !is_php_image(&reference)
    {
        return None;
    }
    let tag = align_tag(reference.tag.as_deref().unwrap_or(""), release)?;
    let original_tag = reference.tag.as_deref().unwrap_or("");
    Some(format!(
        "{prefix}{}{tag}{suffix}",
        &value[..value.len() - original_tag.len()]
    ))
}

fn align_ci_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if line_text.contains("@sha256:") {
        return None;
    }
    let tag = align_tag(&pin.raw, release)?;
    let at = line_text.find(&format!(":{}", pin.raw))?;
    Some(format!(
        "{}:{tag}{}",
        &line_text[..at],
        &line_text[at + 1 + pin.raw.len()..]
    ))
}

fn align_composer_platform(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_COMPOSER.captures(line_text)?;
    if found.get(2)?.as_str() != pin.raw {
        return None;
    }
    let whole = found.get(0)?;
    Some(
        format!(
            "{}{}{}{}",
            &line_text[..whole.start()],
            found.get(1)?.as_str(),
            release,
            found.get(3)?.as_str()
        ) + &line_text[whole.end()..],
    )
}

fn align_php_version_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let value = js_trim(line_text);
    if value != pin.raw {
        return None;
    }
    let trimmed_start = crate::port::drift::types::js_trim_start(line_text);
    let indent = &line_text[..line_text.len() - trimmed_start.len()];
    let prefix = if value.starts_with("php-") {
        "php-"
    } else {
        ""
    };
    Some(format!("{indent}{prefix}{release}"))
}

fn align_tool_versions_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    if found.get(2)?.as_str() != pin.raw {
        return None;
    }
    Some(format!(
        "{}{release}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_setup_php_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.raw.contains("${{") {
        return None;
    }
    let found = ALIGN_SETUP_PHP.captures(line_text).ok().flatten()?;
    if found.get(3)?.as_str() != pin.raw {
        return None;
    }
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{release}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind == PinKind::Floor {
        return None;
    }
    let release_parts: Vec<&str> = release.split('.').collect();
    if release_parts.len() != 2
        || release_parts
            .iter()
            .any(|part| part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    if pin.source.ends_with(" FROM") {
        return align_image(pin, line_text, release);
    }
    match pin.source.as_str() {
        SOURCE_PHP_VERSION => align_php_version_line(pin, line_text, release),
        SOURCE_TOOL_VERSIONS => align_tool_versions_line(pin, line_text, release),
        SOURCE_COMPOSER_PLATFORM => align_composer_platform(pin, line_text, release),
        SOURCE_GITLAB | SOURCE_CIRCLECI => align_ci_image(pin, line_text, release),
        SOURCE_SETUP_PHP => align_setup_php_line(pin, line_text, release),
        _ => None,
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
            "php-version" => collect_php_version(&contents, &path, &mut pins)?,
            "tool-versions" => collect_tool_versions(&contents, &path, &mut pins)?,
            "composer" => collect_composer_json(&contents, &path, &mut pins)?,
            "composer-lock" => collect_composer_lock(&contents, &path, &mut pins)?,
            "dockerfile" => collect_dockerfile(&contents, &path, &mut pins),
            "workflow" => collect_workflow(&contents, &path, &mut pins),
            "gitlab" => {
                let items: Vec<(String, usize)> = gitlab_references(&contents)
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins(&items, SOURCE_GITLAB, &path, &mut pins);
            }
            _ => {
                let items: Vec<(String, usize)> = parse_circleci(&contents)
                    .declarations
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins(&items, SOURCE_CIRCLECI, &path, &mut pins);
            }
        }
    }
    Ok(pins)
}

pub const PHP_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "php",
    collect,
    align: Some(align),
};

pub fn php_drift_collector() -> DriftCollector {
    PHP_DRIFT_COLLECTOR
}

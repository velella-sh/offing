//! Port of `src/drift/java.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::github_actions_matrix::{Node, Scalar, ScalarValue};
use crate::port::detectors::java::jdk_version::parse_jdk_version;
use crate::port::detectors::java::parse_gradle::parse_gradle;
use crate::port::detectors::java::parse_pins::{
    parse_java_version, parse_sdkmanrc, parse_tool_versions,
};
use crate::port::detectors::java::parse_pom::parse_pom;
use crate::port::drift::types::{
    DriftCollector, PinKind, RuntimePin, dockerfile_declarations, js_fancy_regex, js_regex,
    js_trim, json_line, json_str, map_node, node_text, parse_image_ref, path_basename,
    read_text_optional, walk_files, yaml_document,
};
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;

const MAXIMUM_INPUT_BYTES: u64 = 1024 * 1024;
const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".gradle",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const DIRECT_IMAGE_FAMILIES: &[&str] = &["eclipse-temurin", "openjdk", "amazoncorretto"];
const BUILD_IMAGE_FAMILIES: &[&str] = &["maven", "gradle"];
const COMPILER_SOURCE: &str = "pom.xml compiler setting";
const FLOATING_REASON: &str = "the value is floating, which Offing does not resolve offline";
const EXPRESSION_REASON: &str = "the value is an expression, which Offing does not expand";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static IMAGE_FAMILY: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)(?:^|[\/:])(?:eclipse-temurin|temurin|openjdk|amazoncorretto|corretto|maven|gradle)(?:[:\/@]|$)")
        .expect("image family")
});
static BUILD_JDK_TAG: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(
        r"(?i)(jdk[-_]?|(?:eclipse-temurin|temurin|amazoncorretto|corretto|openjdk|zulu|liberica|sapmachine)[-_])(\d+)(?=$|[-_])",
    )
    .expect("build jdk tag")
});
static SETUP_JAVA: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^actions/setup-java@").expect("setup java"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static FLOATING_VALUE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(?:latest|system|lts|default)$").expect("floating value"));
static LEADING_JDK: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(\d+(?:\.\d+)*)(?:\.(?:x|\*))?").expect("leading jdk"));
static BUILD_FILE_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)\.ya?ml$").expect("yaml"));
static TOKEN: LazyLock<Regex> = LazyLock::new(|| js_regex(r#"[^\s"'#]+"#).expect("token"));
static ALIGN_SDKMANRC: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*java\s*=\s*)(\S+)(\s*)$").expect("align sdkmanrc"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*java\s+)(\S+)(.*)$").expect("align tool versions"));
static ALIGN_SETUP_JAVA: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*(?:-\s*)?java-version\s*:\s*)(["']?)([^"'#\s]+)(\2)(.*)$"#)
        .expect("align setup java")
});

fn is_candidate_name(path: &str) -> bool {
    let name = path_basename(path);
    if name == "pom.xml"
        || name == "build.gradle"
        || name == "build.gradle.kts"
        || name == ".java-version"
        || name == ".sdkmanrc"
        || name == ".tool-versions"
        || name == ".gitlab-ci.yml"
        || DOCKERFILE_NAME.is_match(&name)
    {
        return true;
    }
    if path.ends_with(".circleci/config.yml") {
        return true;
    }
    path.starts_with(".github/workflows/")
        && BUILD_FILE_NAME.is_match(&name)
        && !path[".github/workflows/".len()..].contains('/')
}

fn candidate_kind(name: &str, path: &str) -> Option<&'static str> {
    if name == "pom.xml" {
        Some("pom")
    } else if name == "build.gradle" || name == "build.gradle.kts" {
        Some("gradle")
    } else if name == ".java-version" {
        Some("java-version")
    } else if name == ".sdkmanrc" {
        Some("sdkmanrc")
    } else if name == ".tool-versions" {
        Some("tool-versions")
    } else if DOCKERFILE_NAME.is_match(name) {
        Some("dockerfile")
    } else if name == ".gitlab-ci.yml" {
        Some("gitlab")
    } else if name == "config.yml" && path.ends_with(".circleci/config.yml") {
        Some("circleci")
    } else if BUILD_FILE_NAME.is_match(name) {
        Some("workflow")
    } else {
        None
    }
}

fn make_pin(
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    release: Option<String>,
    unresolved: Option<String>,
    kind: PinKind,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    pin.release = release;
    pin.unresolved = unresolved;
    pin
}

fn unresolved_reason(value: &str) -> &'static str {
    if FLOATING_VALUE.is_match(js_trim(value)) {
        FLOATING_REASON
    } else {
        EXPRESSION_REASON
    }
}

fn declaration_reason(source: &str, value: &str) -> String {
    if source == COMPILER_SOURCE && value.contains("${") {
        "the value is a property reference, which Offing does not expand".to_owned()
    } else if source.ends_with("toolchain") || source.ends_with("compatibility") {
        "the value is a Gradle expression, which Offing does not evaluate".to_owned()
    } else {
        unresolved_reason(value).to_owned()
    }
}

fn add_jdk_declaration(pins: &mut Vec<RuntimePin>, path: &str, source: &str, declaration: &Value) {
    let kind = if json_str(declaration, "role") == "compile-level" {
        PinKind::Floor
    } else {
        PinKind::Pin
    };
    let value = json_str(declaration, "value");
    let line = json_line(declaration);
    if json_str(declaration, "kind") == "jdk" {
        let major = declaration
            .get("major")
            .and_then(Value::as_u64)
            .map(|major| major.to_string());
        pins.push(make_pin(path, line, source, value, major, None, kind));
    } else {
        let reason = declaration_reason(source, value);
        pins.push(make_pin(
            path,
            line,
            source,
            value,
            None,
            Some(reason),
            kind,
        ));
    }
}

fn add_java_image(pins: &mut Vec<RuntimePin>, path: &str, source: &str, value: &str, line: usize) {
    if let Some(pin) = java_image_pin(path, source, value, line) {
        pins.push(pin);
        return;
    }
    if IMAGE_FAMILY.is_match(value) {
        pins.push(make_pin(
            path,
            line,
            source,
            value,
            None,
            Some("the image reference is dynamic, which Offing does not expand".to_owned()),
            PinKind::Pin,
        ));
    }
}

fn jdk_major(text: &str) -> Option<String> {
    let parsed = parse_jdk_version(text).ok().flatten()?;
    parsed
        .get("major")
        .and_then(Value::as_u64)
        .map(|major| major.to_string())
}

fn leading_jdk_major(value: &str) -> Option<String> {
    let trimmed = js_trim(value);
    if let Some(captures) = LEADING_JDK.captures(trimmed)
        && let Some(version) = captures.get(1)
        && let Some(major) = jdk_major(version.as_str())
    {
        return Some(major);
    }
    jdk_major(trimmed)
}

struct ImageFamily {
    kind: &'static str,
    tag: Option<String>,
}

fn image_family(value: &str) -> Option<ImageFamily> {
    let reference = parse_image_ref(value)?;
    let repository = reference.repository.to_lowercase();
    let name = repository.rsplit('/').next().unwrap_or(&repository);
    let kind = if DIRECT_IMAGE_FAMILIES.contains(&name) {
        "direct"
    } else if BUILD_IMAGE_FAMILIES.contains(&name) {
        "build"
    } else {
        return None;
    };
    Some(ImageFamily {
        kind,
        tag: reference.tag,
    })
}

fn java_image_pin(path: &str, source: &str, value: &str, line: usize) -> Option<RuntimePin> {
    let family = image_family(value)?;
    if family.kind == "direct" {
        let Some(tag) = family.tag.as_deref() else {
            return Some(make_pin(
                path,
                line,
                source,
                value,
                None,
                Some("the image has no tag, so it selects the floating default".to_owned()),
                PinKind::Pin,
            ));
        };
        let Some(major) = leading_jdk_major(tag) else {
            return Some(make_pin(
                path,
                line,
                source,
                tag,
                None,
                Some("the image tag does not name a JDK release".to_owned()),
                PinKind::Pin,
            ));
        };
        return Some(make_pin(
            path,
            line,
            source,
            tag,
            Some(major),
            None,
            PinKind::Pin,
        ));
    }
    let tag = family.tag?;
    let captures = BUILD_JDK_TAG.captures(&tag).ok().flatten()?;
    let version = captures.get(2)?.as_str();
    let major = jdk_major(version)?;
    Some(make_pin(
        path,
        line,
        source,
        &tag,
        Some(major),
        None,
        PinKind::Pin,
    ))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupJavaVersion {
    pub value: String,
    pub line: usize,
    pub direct: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

fn add_setup_java_version(
    versions: &mut Vec<SetupJavaVersion>,
    node: &Node,
    direct: bool,
    group: Option<String>,
) {
    if !node.is_scalar() {
        return;
    }
    let Some(value) = node_text(node) else {
        return;
    };
    if value.is_empty() {
        return;
    }
    versions.push(SetupJavaVersion {
        value,
        line: node.line,
        direct,
        group,
    });
}

fn append_java_versions_of_step(
    versions: &mut Vec<SetupJavaVersion>,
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
    if !SETUP_JAVA.is_match(uses) {
        return;
    }
    let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
        return;
    };
    let Some(version) = map_node(inputs, "java-version").filter(|node| node.is_scalar()) else {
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
    let Some(list) = list else {
        add_setup_java_version(versions, version, true, None);
        return;
    };
    let key = key.unwrap_or_default();
    let group = format!("matrix:{key}@{}", list.line);
    if list.is_seq() {
        for item in list.seq_items().unwrap_or(&[]) {
            add_setup_java_version(versions, item, false, Some(group.clone()));
        }
    } else {
        add_setup_java_version(versions, list, false, Some(group));
    }
}

/// Read the `java-version` values of `actions/setup-java` steps in one workflow.
pub fn setup_java_versions(contents: &str) -> Vec<SetupJavaVersion> {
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
                append_java_versions_of_step(&mut versions, step, matrix);
            }
        }
    }
    versions
}

fn setup_java_pin(path: &str, version: &SetupJavaVersion) -> RuntimePin {
    let source = format!(
        "{path} actions/setup-java java-version{}",
        if version.direct { "" } else { " matrix" }
    );
    if version.value.contains("${{") {
        return make_pin(
            path,
            version.line,
            &source,
            &version.value,
            None,
            Some(EXPRESSION_REASON.to_owned()),
            PinKind::Pin,
        );
    }
    let Some(major) = leading_jdk_major(&version.value) else {
        return make_pin(
            path,
            version.line,
            &source,
            &version.value,
            None,
            Some("the value does not name a JDK release".to_owned()),
            PinKind::Pin,
        );
    };
    make_pin(
        path,
        version.line,
        &source,
        &version.value,
        Some(major),
        None,
        PinKind::Pin,
    )
}

fn setup_java_pins(path: &str, contents: &str) -> Vec<RuntimePin> {
    setup_java_versions(contents)
        .into_iter()
        .map(|version| {
            let mut pin = setup_java_pin(path, &version);
            if let Some(group) = version.group {
                pin.group = Some(format!("{path}:{group}"));
            }
            pin
        })
        .collect()
}

fn pom_pins(path: &str, contents: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for declaration in parse_pom(contents)? {
        let kind = json_str(&declaration, "kind");
        if kind == "jdk" || kind == "dynamic" {
            add_jdk_declaration(&mut pins, path, COMPILER_SOURCE, &declaration);
        }
    }
    Ok(pins)
}

fn gradle_pins(path: &str, name: &str, contents: &str) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in parse_gradle(contents, None) {
        let kind = json_str(&declaration, "kind");
        if kind != "jdk" && kind != "dynamic" {
            continue;
        }
        let source = if json_str(&declaration, "role") == "toolchain" {
            format!("{name} toolchain")
        } else {
            format!("{name} compatibility")
        };
        add_jdk_declaration(&mut pins, path, &source, &declaration);
    }
    pins
}

fn declared_pins(path: &str, source: &str, declarations: Vec<Value>) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in declarations {
        add_jdk_declaration(&mut pins, path, source, &declaration);
    }
    pins
}

fn dockerfile_pins(path: &str, name: &str, contents: &str) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for declaration in dockerfile_declarations(contents) {
        match declaration {
            DockerfileDeclaration::Image { value, line } => {
                add_java_image(&mut pins, path, &format!("{name} FROM"), &value, line);
            }
            DockerfileDeclaration::Runtime {
                runtime,
                value,
                line,
            } if runtime == "java" => {
                let major = leading_jdk_major(&value);
                pins.push(match major {
                    Some(major) => make_pin(
                        path,
                        line,
                        &format!("{name} RUN"),
                        &value,
                        Some(major),
                        None,
                        PinKind::Pin,
                    ),
                    None => make_pin(
                        path,
                        line,
                        &format!("{name} RUN"),
                        &value,
                        None,
                        Some("the value does not name a JDK release".to_owned()),
                        PinKind::Pin,
                    ),
                });
            }
            DockerfileDeclaration::Dynamic { value, line } if IMAGE_FAMILY.is_match(&value) => {
                pins.push(make_pin(
                    path,
                    line,
                    &format!("{name} FROM"),
                    &value,
                    None,
                    Some("the image reference is dynamic, which Offing does not expand".to_owned()),
                    PinKind::Pin,
                ));
            }
            _ => {}
        }
    }
    pins
}

fn image_pins(path: &str, items: &[(String, usize)]) -> Vec<RuntimePin> {
    let mut pins = Vec::new();
    for (value, line) in items {
        add_java_image(&mut pins, path, &format!("{path} image"), value, *line);
    }
    pins
}

fn is_literal_jdk_value(value: &str) -> bool {
    parse_jdk_version(value).ok().flatten().is_some()
}

fn build_jdk_replacement(text: &str, release: &str) -> Option<String> {
    let captures = BUILD_JDK_TAG.captures(text).ok().flatten()?;
    let version = captures.get(2)?;
    Some(format!(
        "{}{release}{}",
        &text[..version.start()],
        &text[version.end()..]
    ))
}

fn align_image_line(line_text: &str, raw: &str, release: &str) -> Option<String> {
    for found in TOKEN.find_iter(line_text) {
        let token = found.as_str();
        let match_index = found.start();
        let leading = token
            .bytes()
            .take_while(|byte| matches!(byte, b'[' | b'(' | b'{' | b','))
            .count();
        let trailing = token
            .bytes()
            .rev()
            .take_while(|byte| matches!(byte, b']' | b')' | b'}' | b',' | b';'))
            .count();
        let end = token.len().saturating_sub(trailing);
        let core = if leading <= end {
            &token[leading..end]
        } else {
            ""
        };
        let Some(reference) = parse_image_ref(core) else {
            continue;
        };
        if reference.tag.as_deref() != Some(raw) || reference.digest.is_some() {
            continue;
        }
        let Some(family) = image_family(core) else {
            continue;
        };
        let replacement = if family.kind == "direct" {
            if raw.is_empty() || !raw.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            format!("{}{release}", &core[..core.len().saturating_sub(raw.len())])
        } else {
            build_jdk_replacement(core, release)?
        };
        let start = match_index + leading;
        return Some(format!(
            "{}{replacement}{}",
            &line_text[..start],
            &line_text[start + core.len()..]
        ));
    }
    None
}

fn align_java_version_file(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if js_trim(line_text) != pin.raw || !is_literal_jdk_value(&pin.raw) {
        return None;
    }
    let index = line_text.find(&pin.raw)?;
    Some(format!(
        "{}{release}{}",
        &line_text[..index],
        &line_text[index + pin.raw.len()..]
    ))
}

fn align_sdkmanrc_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_SDKMANRC.captures(line_text)?;
    if found.get(2)?.as_str() != pin.raw || !is_literal_jdk_value(&pin.raw) {
        return None;
    }
    Some(format!(
        "{}{release}{}",
        found.get(1)?.as_str(),
        found.get(3)?.as_str()
    ))
}

fn align_tool_versions_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    if found.get(2)?.as_str() != pin.raw || !is_literal_jdk_value(&pin.raw) {
        return None;
    }
    Some(format!(
        "{}{release}{}",
        found.get(1)?.as_str(),
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_setup_java_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if !is_literal_jdk_value(&pin.raw) {
        return None;
    }
    let found = ALIGN_SETUP_JAVA.captures(line_text).ok().flatten()?;
    if found.get(3)?.as_str() != pin.raw {
        return None;
    }
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{release}{quote}{}",
        found.get(1)?.as_str(),
        found.get(5).map(|m| m.as_str()).unwrap_or("")
    ))
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if release.is_empty() || !release.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if pin.source == ".java-version" {
        align_java_version_file(pin, line_text, release)
    } else if pin.source == ".sdkmanrc java" {
        align_sdkmanrc_line(pin, line_text, release)
    } else if pin.source == ".tool-versions java" {
        align_tool_versions_line(pin, line_text, release)
    } else if pin.source.ends_with("actions/setup-java java-version") {
        align_setup_java_line(pin, line_text, release)
    } else if pin.source.ends_with(" FROM") || pin.source.ends_with(" image") {
        align_image_line(line_text, &pin.raw, release)
    } else {
        None
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    let files = walk_files(root, SKIPPED_DIRECTORIES, &|name, directory| {
        let absolute = crate::port::detectors::package_support::resolve_path(directory, &[name]);
        let path = relative_posix(root, &absolute).ok()?;
        is_candidate_name(&path).then_some(())
    });
    for (_, file) in files {
        let path = relative_posix(root, &file)?;
        let name = path_basename(&file);
        let Some(kind) = candidate_kind(&name, &path) else {
            continue;
        };
        let Some(contents) = candidate_text(&file) else {
            continue;
        };
        match kind {
            "pom" => pins.extend(pom_pins(&path, &contents)?),
            "gradle" => pins.extend(gradle_pins(&path, &name, &contents)),
            "java-version" => {
                pins.extend(declared_pins(
                    &path,
                    ".java-version",
                    parse_java_version(&contents)?,
                ));
            }
            "sdkmanrc" => {
                pins.extend(declared_pins(
                    &path,
                    ".sdkmanrc java",
                    parse_sdkmanrc(&contents)?,
                ));
            }
            "tool-versions" => {
                pins.extend(declared_pins(
                    &path,
                    ".tool-versions java",
                    parse_tool_versions(&contents)?,
                ));
            }
            "dockerfile" => pins.extend(dockerfile_pins(&path, &name, &contents)),
            "gitlab" => {
                let items: Vec<(String, usize)> = gitlab_references(&contents)
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                pins.extend(image_pins(&path, &items));
            }
            "circleci" => {
                let parsed = parse_circleci(&contents);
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
                pins.extend(image_pins(&path, &items));
            }
            "workflow" => pins.extend(setup_java_pins(&path, &contents)),
            _ => {}
        }
    }
    Ok(pins)
}

fn candidate_text(file: &str) -> Option<String> {
    let metadata = std::fs::metadata(file).ok()?;
    if metadata.len() > MAXIMUM_INPUT_BYTES {
        return None;
    }
    read_text_optional(file)
}

pub const JAVA_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "java",
    collect,
    align: Some(align),
};

pub fn java_collector() -> DriftCollector {
    JAVA_COLLECTOR
}

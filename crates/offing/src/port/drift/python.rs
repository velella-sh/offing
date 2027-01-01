//! Port of `src/drift/python.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::DockerfileDeclaration;
use crate::port::detectors::github_actions_matrix::{Node, Scalar, ScalarValue};
use crate::port::drift::dockerfile_arg::arg_images;
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, Resolved, RuntimePin, dockerfile_declarations,
    js_fancy_regex, js_is_whitespace, js_regex, js_trim, js_trim_start, map_node, node_text,
    parse_image_ref, path_basename, read_text_optional, split_crlf_lines, walk_files,
    yaml_document,
};
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::version_files::conda::parse_conda_environment;

const ROOT_FILES: &[&str] = &[
    ".python-version",
    ".tool-versions",
    "runtime.txt",
    "Pipfile",
    "pyproject.toml",
    "setup.cfg",
    "setup.py",
];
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
const PYTHON_CI_IMAGES: &[&str] = &["library/python", "cimg/python", "circleci/python"];

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static AZURE_PIPELINES_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^azure-pipelines\.ya?ml$").expect("azure"));
static ENVIRONMENT_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^environment\.ya?ml$").expect("environment"));
static WORKFLOW_PATH: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\.github/workflows/[^/]+\.ya?ml$").expect("workflow"));
static PYTHON_IMAGE_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(?:[a-z0-9.-]+/)?(?:library/|cimg/|circleci/)?python(?::|@|$)")
        .expect("python image prefix")
});
static PYTHON_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^python[-_ ]?").expect("python prefix"));
static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^v?(\d+)(?:\.(\d+|x|\*))?(?:\.(\d+|x|\*))?(?:[-+._a-zA-Z].*)?$")
        .expect("python version")
});
static LOWER_BOUND: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^\s*(>=|<=|===|==|!=|~=|~|\^|>|<)?\s*v?(\d+)(?:\.(\d+|x|\*))?(?:\.(\d+|x|\*))?.*$")
        .expect("lower bound")
});
static TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\d+(?:\.\d+){0,2})").expect("tag version"));
static OPEN_MINOR: LazyLock<Regex> = LazyLock::new(|| js_regex(r"(?i)^[x*]$").expect("open minor"));
static HEADER: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*\[([^\]]+)\]\s*(?:#.*)?$").expect("toml header"));
static INI_HEADER: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*\[([^\]]+)\]\s*$").expect("ini header"));
static INI_OPTION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^(\s*)([A-Za-z0-9_-]+)\s*[=:]\s*(.*)$").expect("ini option"));
static SECTION_LINE: LazyLock<Regex> = LazyLock::new(|| js_regex(r"^\s*\[").expect("section line"));
static TOOL_VERSIONS_ENTRY: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*python\s+(.+?)\s*$").expect("tool versions"));
static RUNTIME_TXT: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\s*python[-_]\s*(\S+)\s*$").expect("runtime txt"));
static SETUP_PY: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"\bpython_requires\s*=\s*(["'])([^"'\\\r\n]*)\1"#).expect("setup.py")
});
static SETUP_PYTHON: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^actions/setup-python@").expect("setup python"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static ALIGN_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(\s*)(python[-_]?)?(v?\d+(?:\.\d+)*)(\s*)$").expect("align version")
});
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(\s*python\s+)(\S+)(\s*(?:#.*)?\s*)$").expect("align tool versions")
});
static ALIGN_RUNTIME_TXT: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^(\s*python[-_])(\S+)(\s*)$").expect("align runtime txt"));
static ALIGN_PIPFILE: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(
        r#"^(\s*(?:python_version|python_full_version)\s*=\s*)(["'])([^"']*)\2(\s*(?:#.*)?)$"#,
    )
    .expect("align pipfile")
});
static ALIGN_DOCKERFILE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)([\s\S]*)$").expect("align dockerfile")
});
static ALIGN_SETUP_PYTHON: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"^(\s*python-version\s*:\s*)(["']?)([^"'#\s]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup python")
});

fn file_collector(path: &str, name: &str) -> Option<&'static str> {
    if ROOT_FILES.contains(&name) {
        return Some("root");
    }
    if DOCKERFILE_NAME.is_match(name) {
        return Some("dockerfile");
    }
    if name == ".gitlab-ci.yml" {
        return Some("gitlab");
    }
    if name == "config.yml" && path.ends_with(".circleci/config.yml") {
        return Some("circleci");
    }
    if AZURE_PIPELINES_NAME.is_match(name) {
        return Some("azure");
    }
    if ENVIRONMENT_NAME.is_match(name) {
        return Some("conda");
    }
    if WORKFLOW_PATH.is_match(path) {
        return Some("workflow");
    }
    None
}

fn split_ws(text: &str) -> Vec<&str> {
    text.split(js_is_whitespace)
        .filter(|part| !part.is_empty())
        .collect()
}

fn cut_comment(text: &str) -> &str {
    match text.find('#') {
        Some(index) => &text[..index],
        None => text,
    }
}

fn resolve_python(value: &str) -> Resolved {
    let trimmed = PYTHON_PREFIX.replace(js_trim(value), "").into_owned();
    if trimmed.is_empty() {
        return Resolved::unresolved("the value is empty.");
    }
    let Some(captures) = VERSION.captures(&trimmed) else {
        return Resolved::unresolved(format!("\"{trimmed}\" is not a version Offing reads."));
    };
    let minor = captures.get(2).map(|m| m.as_str());
    let Some(minor) = minor else {
        return Resolved::unresolved(format!(
            "\"{trimmed}\" names no minor version, so the release line is unknown."
        ));
    };
    if OPEN_MINOR.is_match(minor) {
        return Resolved::unresolved(format!(
            "\"{trimmed}\" names no minor version, so the release line is unknown."
        ));
    }
    let major = normalize_number(captures.get(1).map(|m| m.as_str()).unwrap_or("0"));
    Resolved::release(format!("{major}.{}", normalize_number(minor)))
}

fn normalize_number(digits: &str) -> String {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn resolve_floor(constraint: &str) -> Resolved {
    let trimmed = js_trim(constraint);
    if trimmed.is_empty() || trimmed == "*" {
        return Resolved::unresolved("the constraint names no minimum version.");
    }
    for clause in trimmed.split(',') {
        let Some(captures) = LOWER_BOUND.captures(clause) else {
            continue;
        };
        let operator = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        if operator == "<" || operator == "<=" || operator == "!=" {
            continue;
        }
        let minor = captures.get(3).map(|m| m.as_str());
        let Some(minor) = minor else {
            return Resolved::unresolved(format!(
                "\"{trimmed}\" names no minimum minor version, so the release line is unknown."
            ));
        };
        if OPEN_MINOR.is_match(minor) {
            return Resolved::unresolved(format!(
                "\"{trimmed}\" names no minimum minor version, so the release line is unknown."
            ));
        }
        let major = normalize_number(captures.get(2).map(|m| m.as_str()).unwrap_or("0"));
        return Resolved::release(format!("{major}.{}", normalize_number(minor)));
    }
    Resolved::unresolved(format!("\"{trimmed}\" names no minimum version."))
}

fn resolve_tag(tag: Option<&str>) -> Resolved {
    let Some(tag) = tag else {
        return Resolved::unresolved("the image names no tag.");
    };
    let Some(version) = TAG_VERSION
        .captures(tag)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str())
    else {
        return Resolved::unresolved(format!("the tag \"{tag}\" names no version."));
    };
    resolve_python(version)
}

fn is_python_image(reference: &ImageReference, names: &[&str]) -> bool {
    reference.registry == "docker.io" && names.contains(&reference.repository.as_str())
}

fn names_python_image(value: &str) -> bool {
    PYTHON_IMAGE_PREFIX.is_match(value)
}

#[allow(clippy::too_many_arguments)]
fn add_pin(
    pins: &mut Vec<RuntimePin>,
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    kind: PinKind,
    resolved: Resolved,
    group: Option<String>,
) {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    pin.group = group;
    resolved.apply_to(&mut pin);
    pins.push(pin);
}

fn toml_line(lines: &[&str], section: &str, key: &str) -> Option<usize> {
    let mut current = String::new();
    let pattern = js_regex(&format!(r"^\s*{}\s*=", regex::escape(key))).ok()?;
    for (index, line) in lines.iter().enumerate() {
        if let Some(captures) = HEADER.captures(line) {
            let header = captures.get(1).map(|m| m.as_str()).unwrap_or("");
            current = js_trim(header).to_owned();
            continue;
        }
        if current == section && pattern.is_match(line) {
            return Some(index + 1);
        }
    }
    None
}

fn ini_value(lines: &[&str], section: &str, key: &str) -> Option<(usize, String)> {
    let mut current = String::new();
    let mut index = 0usize;
    while index < lines.len() {
        let line = lines[index];
        if let Some(captures) = INI_HEADER.captures(line) {
            current = js_trim(captures.get(1).map(|m| m.as_str()).unwrap_or("")).to_lowercase();
            index += 1;
            continue;
        }
        if current != section {
            index += 1;
            continue;
        }
        let Some(captures) = INI_OPTION.captures(line) else {
            index += 1;
            continue;
        };
        let whitespace = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let option_name = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        if option_name.to_lowercase() != key {
            index += 1;
            continue;
        }
        let indent = whitespace.encode_utf16().count();
        let start = index + 1;
        let mut parts = vec![js_trim(captures.get(3).map(|m| m.as_str()).unwrap_or("")).to_owned()];
        let mut next = index + 1;
        while next < lines.len() {
            let continuation = lines[next];
            if js_trim(continuation).is_empty() {
                next += 1;
                continue;
            }
            let continuation_indent = continuation.encode_utf16().count()
                - js_trim_start(continuation).encode_utf16().count();
            if continuation_indent <= indent || SECTION_LINE.is_match(continuation) {
                break;
            }
            parts.push(js_trim(continuation).to_owned());
            next += 1;
        }
        let value = parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(",");
        return Some((start, value));
    }
    None
}

fn collect_tool_versions_entries(pins: &mut Vec<RuntimePin>, path: &str, lines: &[&str]) {
    for (index, line) in lines.iter().enumerate() {
        let Some(captures) = TOOL_VERSIONS_ENTRY.captures(line) else {
            continue;
        };
        let versions = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let text = js_trim(cut_comment(versions));
        let values = split_ws(text);
        for value in values {
            add_pin(
                pins,
                path,
                index + 1,
                ".tool-versions",
                value,
                PinKind::Pin,
                resolve_python(value),
                Some(format!(".tool-versions:{path}:{}", index + 1)),
            );
        }
    }
}

fn collect_python_version_file(pins: &mut Vec<RuntimePin>, path: &str, lines: &[&str]) {
    for (index, line) in lines.iter().enumerate() {
        let value = js_trim(cut_comment(line));
        if value.is_empty() {
            continue;
        }
        add_pin(
            pins,
            path,
            index + 1,
            ".python-version",
            value,
            PinKind::Pin,
            resolve_python(value),
            Some(format!(".python-version:{path}")),
        );
    }
}

fn collect_runtime_txt(pins: &mut Vec<RuntimePin>, path: &str, lines: &[&str]) {
    for (index, line) in lines.iter().enumerate() {
        let stripped = cut_comment(line);
        let Some(captures) = RUNTIME_TXT.captures(stripped) else {
            continue;
        };
        let version = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        add_pin(
            pins,
            path,
            index + 1,
            "runtime.txt",
            js_trim(line),
            PinKind::Pin,
            resolve_python(version),
            None,
        );
    }
}

fn parse_toml_required(contents: &str) -> CoreResult<Value> {
    crate::port::detectors::python::shared::parse_toml_document(contents)
        .ok_or_else(|| JsError::error("Invalid TOML document"))
}

fn collect_pipfile(
    pins: &mut Vec<RuntimePin>,
    path: &str,
    contents: &str,
    lines: &[&str],
) -> CoreResult<()> {
    let document = parse_toml_required(contents)?;
    let Some(requires) = document.get("requires").and_then(Value::as_object) else {
        return Ok(());
    };
    for key in ["python_version", "python_full_version"] {
        let Some(value) = requires.get(key).and_then(Value::as_str) else {
            continue;
        };
        if let Some(line) = toml_line(lines, "requires", key) {
            add_pin(
                pins,
                path,
                line,
                "Pipfile requires",
                value,
                PinKind::Pin,
                resolve_python(value),
                None,
            );
        }
    }
    Ok(())
}

fn collect_pyproject_toml(
    pins: &mut Vec<RuntimePin>,
    path: &str,
    contents: &str,
    lines: &[&str],
) -> CoreResult<()> {
    let document = parse_toml_required(contents)?;
    let requires = document
        .get("project")
        .and_then(Value::as_object)
        .and_then(|project| project.get("requires-python"))
        .and_then(Value::as_str);
    if let Some(requires) = requires
        && let Some(line) = toml_line(lines, "project", "requires-python")
    {
        add_pin(
            pins,
            path,
            line,
            "pyproject.toml requires-python",
            requires,
            PinKind::Floor,
            resolve_floor(requires),
            None,
        );
    }
    let python = document
        .get("tool")
        .and_then(Value::as_object)
        .and_then(|tool| tool.get("poetry"))
        .and_then(Value::as_object)
        .and_then(|poetry| poetry.get("dependencies"))
        .and_then(Value::as_object)
        .and_then(|dependencies| dependencies.get("python"))
        .and_then(Value::as_str);
    if let Some(python) = python
        && let Some(line) = toml_line(lines, "tool.poetry.dependencies", "python")
    {
        add_pin(
            pins,
            path,
            line,
            "pyproject.toml poetry python",
            python,
            PinKind::Floor,
            resolve_floor(python),
            None,
        );
    }
    Ok(())
}

fn collect_setup_cfg(pins: &mut Vec<RuntimePin>, path: &str, lines: &[&str]) {
    if let Some((line, value)) = ini_value(lines, "options", "python_requires") {
        add_pin(
            pins,
            path,
            line,
            "setup.cfg python_requires",
            &value,
            PinKind::Floor,
            resolve_floor(&value),
            None,
        );
    }
}

fn collect_setup_py(pins: &mut Vec<RuntimePin>, path: &str, lines: &[&str]) {
    for (index, line) in lines.iter().enumerate() {
        if js_trim_start(line).starts_with('#') {
            continue;
        }
        let Ok(Some(captures)) = SETUP_PY.captures(line) else {
            continue;
        };
        let requirement = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        add_pin(
            pins,
            path,
            index + 1,
            "setup.py python_requires",
            requirement,
            PinKind::Floor,
            resolve_floor(requirement),
            None,
        );
    }
}

/// Read root-level Python version sources from one file's contents.
pub fn collect_root_files(
    pins: &mut Vec<RuntimePin>,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    let lines = split_crlf_lines(contents);
    match path_basename(path).as_str() {
        ".python-version" => collect_python_version_file(pins, path, &lines),
        ".tool-versions" => collect_tool_versions_entries(pins, path, &lines),
        "runtime.txt" => collect_runtime_txt(pins, path, &lines),
        "Pipfile" => collect_pipfile(pins, path, contents, &lines)?,
        "pyproject.toml" => collect_pyproject_toml(pins, path, contents, &lines)?,
        "setup.cfg" => collect_setup_cfg(pins, path, &lines),
        "setup.py" => collect_setup_py(pins, path, &lines),
        _ => {}
    }
    Ok(())
}

fn collect_dockerfile(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for declaration in dockerfile_declarations(contents) {
        match declaration {
            DockerfileDeclaration::Dynamic { value, line } => {
                if names_python_image(&value) {
                    add_pin(
                        pins,
                        path,
                        line,
                        "Dockerfile FROM",
                        &value,
                        PinKind::Pin,
                        Resolved::unresolved("the image reference is dynamic."),
                        None,
                    );
                }
            }
            DockerfileDeclaration::Image { value, line } => {
                let Some(reference) = parse_image_ref(&value) else {
                    continue;
                };
                if !is_python_image(&reference, PYTHON_CI_IMAGES) {
                    continue;
                }
                match reference.tag.as_deref() {
                    None => add_pin(
                        pins,
                        path,
                        line,
                        "Dockerfile FROM",
                        &value,
                        PinKind::Pin,
                        Resolved::unresolved("the image names no tag."),
                        None,
                    ),
                    Some(tag) => add_pin(
                        pins,
                        path,
                        line,
                        "Dockerfile FROM",
                        &value,
                        PinKind::Pin,
                        resolve_tag(Some(tag)),
                        None,
                    ),
                }
            }
            _ => {}
        }
    }
    for image in arg_images(
        contents,
        &[
            "python".to_owned(),
            "cimg/python".to_owned(),
            "circleci/python".to_owned(),
        ],
    ) {
        let tag = match image.value.rfind(':') {
            Some(index) => image.value[index + 1..].to_owned(),
            None => image.value.clone(),
        };
        add_pin(
            pins,
            path,
            image.line,
            "Dockerfile ARG",
            &image.value,
            PinKind::Pin,
            resolve_tag(Some(&tag)),
            None,
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupPythonVersion {
    pub value: String,
    pub line: usize,
    pub matrix: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

fn matrix_versions(list: &Node, key: &str) -> Vec<SetupPythonVersion> {
    let items = list.seq_items().unwrap_or(&[]);
    let group = items
        .first()
        .map(|first| format!("matrix:{key}@{}", first.line));
    let mut versions = Vec::new();
    for item in items {
        let Some(value) = node_text(item) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        versions.push(SetupPythonVersion {
            value,
            line: item.line,
            matrix: true,
            group: group.clone(),
        });
    }
    versions
}

fn step_versions(step: &Node, matrix: Option<&Node>) -> Vec<SetupPythonVersion> {
    let Some(uses) = map_node(step, "uses").and_then(|node| match &node.scalar()?.value {
        ScalarValue::String(text) => Some(text.as_str()),
        _ => None,
    }) else {
        return Vec::new();
    };
    if !SETUP_PYTHON.is_match(uses) {
        return Vec::new();
    }
    let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let Some(version) = map_node(inputs, "python-version").filter(|node| node.is_scalar()) else {
        return Vec::new();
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
    if let Some(key) = key
        && let Some(list) = list.filter(|node| node.is_seq())
    {
        return matrix_versions(list, &key);
    }
    let Some(value) = node_text(version) else {
        return Vec::new();
    };
    if value.is_empty() {
        return Vec::new();
    }
    vec![SetupPythonVersion {
        value,
        line: version.line,
        matrix: false,
        group: None,
    }]
}

/// Read the `python-version` values of `actions/setup-python` steps in one workflow.
pub fn setup_python_versions(contents: &str) -> Vec<SetupPythonVersion> {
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
                versions.extend(step_versions(step, matrix));
            }
        }
    }
    versions
}

fn collect_workflow(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for version in setup_python_versions(contents) {
        let resolved = if version.value.contains("${{") {
            Resolved::unresolved("the value is an expression.")
        } else {
            resolve_python(&version.value)
        };
        let source = if version.matrix {
            "setup-python matrix"
        } else {
            "setup-python python-version"
        };
        add_pin(
            pins,
            path,
            version.line,
            source,
            &version.value,
            PinKind::Pin,
            resolved,
            version.group.map(|group| format!("{path}:{group}")),
        );
    }
}

fn collect_gitlab(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for reference in gitlab_references(contents) {
        if reference.reason.as_deref() == Some("dynamic") {
            if names_python_image(&reference.value) {
                add_pin(
                    pins,
                    path,
                    reference.line,
                    "GitLab CI image",
                    &reference.value,
                    PinKind::Pin,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        let Some(image) = parse_image_ref(&reference.value) else {
            continue;
        };
        if !is_python_image(&image, PYTHON_CI_IMAGES) {
            continue;
        }
        add_pin(
            pins,
            path,
            reference.line,
            "GitLab CI image",
            &reference.value,
            PinKind::Pin,
            resolve_tag(image.tag.as_deref()),
            None,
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
            .filter(|item| item.reason != "orb-not-resolved")
            .map(|item| (item.value, item.line, Some(item.reason))),
    );
    for (value, line, reason) in references {
        if reason.as_deref() == Some("dynamic") {
            if names_python_image(&value) {
                add_pin(
                    pins,
                    path,
                    line,
                    "CircleCI image",
                    &value,
                    PinKind::Pin,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        let Some(image) = parse_image_ref(&value) else {
            continue;
        };
        if !is_python_image(&image, PYTHON_CI_IMAGES) {
            continue;
        }
        add_pin(
            pins,
            path,
            line,
            "CircleCI image",
            &value,
            PinKind::Pin,
            resolve_tag(image.tag.as_deref()),
            None,
        );
    }
}

fn collect_conda(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for entry in parse_conda_environment(contents).python {
        if matches!(entry.operator.as_str(), ">=" | ">" | "~=") {
            add_pin(
                pins,
                path,
                entry.line,
                "conda environment.yml",
                &entry.raw,
                PinKind::Floor,
                resolve_floor(&format!("{}{}", entry.operator, entry.version)),
                None,
            );
        } else if matches!(entry.operator.as_str(), "<" | "<=" | "!=") {
            add_pin(
                pins,
                path,
                entry.line,
                "conda environment.yml",
                &entry.raw,
                PinKind::Pin,
                Resolved::unresolved("the constraint names no lower bound."),
                None,
            );
        } else {
            add_pin(
                pins,
                path,
                entry.line,
                "conda environment.yml",
                &entry.raw,
                PinKind::Pin,
                resolve_python(&entry.version),
                None,
            );
        }
    }
}

fn azure_container_images(contents: &str) -> Vec<(String, usize)> {
    let Some(document) = yaml_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let mut references = Vec::new();
    fn add(node: Option<&Node>, references: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        let Some(scalar) = node.scalar() else { return };
        if let ScalarValue::String(value) = &scalar.value {
            references.push((value.clone(), node.line));
        }
    }
    fn add_container(node: Option<&Node>, references: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        if node.is_map() {
            add(map_node(node, "image"), references);
        } else {
            add(Some(node), references);
        }
    }
    fn jobs(node: Option<&Node>, references: &mut Vec<(String, usize)>) {
        let Some(node) = node else { return };
        let Some(items) = node.seq_items() else {
            return;
        };
        for job in items {
            if job.is_map() {
                add_container(map_node(job, "container"), references);
            }
        }
    }
    let root = &document.contents;
    add_container(map_node(root, "container"), &mut references);
    jobs(map_node(root, "jobs"), &mut references);
    if let Some(stages) = map_node(root, "stages")
        && let Some(items) = stages.seq_items()
    {
        for stage in items {
            if stage.is_map() {
                jobs(map_node(stage, "jobs"), &mut references);
            }
        }
    }
    let resources = map_node(root, "resources");
    let containers = resources
        .filter(|node| node.is_map())
        .and_then(|node| map_node(node, "containers"));
    if let Some(containers) = containers
        && let Some(items) = containers.seq_items()
    {
        for container in items {
            add_container(Some(container), &mut references);
        }
    }
    references
}

fn collect_azure(pins: &mut Vec<RuntimePin>, path: &str, contents: &str) {
    for (value, line) in azure_container_images(contents) {
        if value.contains('$') {
            if names_python_image(&value) {
                add_pin(
                    pins,
                    path,
                    line,
                    "Azure Pipelines image",
                    &value,
                    PinKind::Pin,
                    Resolved::unresolved("the image reference is dynamic."),
                    None,
                );
            }
            continue;
        }
        let Some(image) = parse_image_ref(&value) else {
            continue;
        };
        if !is_python_image(&image, PYTHON_CI_IMAGES) {
            continue;
        }
        add_pin(
            pins,
            path,
            line,
            "Azure Pipelines image",
            &value,
            PinKind::Pin,
            resolve_tag(image.tag.as_deref()),
            None,
        );
    }
}

fn align_python_version_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_VERSION.captures(line_text)?;
    Some(format!(
        "{}{}{}{}",
        found.get(1)?.as_str(),
        found.get(2).map(|m| m.as_str()).unwrap_or(""),
        release,
        found.get(4)?.as_str()
    ))
}

fn align_tool_versions_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    let rest = found.get(3).map(|m| m.as_str()).unwrap_or("");
    if !js_trim(cut_comment(rest)).is_empty() {
        return None;
    }
    Some(format!("{}{}{}", found.get(1)?.as_str(), release, rest))
}

fn align_runtime_txt_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_RUNTIME_TXT.captures(line_text)?;
    Some(format!(
        "{}{}{}",
        found.get(1)?.as_str(),
        release,
        found.get(3)?.as_str()
    ))
}

fn align_pipfile_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_PIPFILE.captures(line_text).ok().flatten()?;
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{release}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_dockerfile_from_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_DOCKERFILE.captures(line_text)?;
    let prefix = found.get(1)?.as_str();
    let original = found.get(2)?.as_str();
    let rest = found.get(3).map(|m| m.as_str()).unwrap_or("");
    let image = parse_image_ref(original)?;
    if !is_python_image(&image, PYTHON_CI_IMAGES) {
        return None;
    }
    let tag = image.tag.as_deref()?;
    let replaced = js_regex(r"^\d+(?:\.\d+){0,2}")
        .ok()?
        .replace(tag, release)
        .into_owned();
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

fn align_setup_python_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_SETUP_PYTHON.captures(line_text).ok().flatten()?;
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{release}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

/// Rewrite one line for a Python source, or `None` when the source or line is not understood.
pub fn collect_alignable(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    match pin.source.as_str() {
        ".python-version" => align_python_version_line(pin, line_text, release),
        ".tool-versions" => align_tool_versions_line(pin, line_text, release),
        "runtime.txt" => align_runtime_txt_line(pin, line_text, release),
        "Pipfile requires" => align_pipfile_line(pin, line_text, release),
        "Dockerfile FROM" => align_dockerfile_from_line(pin, line_text, release),
        "setup-python python-version" => align_setup_python_line(pin, line_text, release),
        _ => None,
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    let files = walk_files(root, SKIPPED_DIRECTORIES, &|_name, _directory| Some(()));
    for (_, file) in files {
        let path = relative_posix(root, &file)?;
        let name = path_basename(&file);
        let Some(kind) = file_collector(&path, &name) else {
            continue;
        };
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        match kind {
            "root" => collect_root_files(&mut pins, &path, &contents)?,
            "dockerfile" => collect_dockerfile(&mut pins, &path, &contents),
            "gitlab" => collect_gitlab(&mut pins, &path, &contents),
            "circleci" => collect_circleci(&mut pins, &path, &contents),
            "azure" => collect_azure(&mut pins, &path, &contents),
            "conda" => collect_conda(&mut pins, &path, &contents),
            "workflow" => collect_workflow(&mut pins, &path, &contents),
            _ => {}
        }
    }
    Ok(pins)
}

pub fn align(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    collect_alignable(pin, line_text, release)
}

pub const PYTHON_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "python",
    collect,
    align: Some(align),
};

pub fn python_collector() -> DriftCollector {
    PYTHON_COLLECTOR
}

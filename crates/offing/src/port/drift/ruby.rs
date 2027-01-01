//! Port of `src/drift/ruby.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::github_actions_matrix::{Node, Scalar, ScalarValue};
use crate::port::detectors::ruby::parse_gemfile::parse_gemfile;
use crate::port::detectors::ruby::parse_gemfile_lock::parse_gemfile_lock;
use crate::port::detectors::ruby::parse_gemspec::parse_gemspec;
use crate::port::detectors::ruby::parse_ruby_runtime::{
    MAXIMUM_INPUT_BYTES, PINNED_RUBY_VERSION, parse_ruby_version, parse_tool_versions,
};
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, RuntimePin, js_is_whitespace, js_trim, json_line,
    json_str, map_node, node_text, parse_image_ref, path_basename, posix_dirname,
    read_text_optional, split_crlf_lines, walk_files, yaml_document,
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
const SOURCE_RUBY_VERSION: &str = ".ruby-version";
const SOURCE_TOOL_VERSIONS: &str = ".tool-versions";
const SOURCE_GEMFILE: &str = "Gemfile ruby";
const SOURCE_GEMFILE_LOCK: &str = "Gemfile.lock RUBY VERSION";
const SOURCE_GEMSPEC: &str = "gemspec required_ruby_version";
const SOURCE_DOCKERFILE_FROM: &str = "Dockerfile FROM";
const SOURCE_DOCKERFILE_RUN: &str = "Dockerfile RUN";
const SOURCE_SETUP_RUBY: &str = "GitHub Actions ruby/setup-ruby ruby-version";
const SOURCE_GITLAB: &str = "GitLab CI image";
const SOURCE_CIRCLECI: &str = "CircleCI image";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.ya?ml$").expect("workflow"));
static GEMFILE_RUBY: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"^\s*ruby\s+(["'])([^"'#]*)\1\s*(?:#.*)?$"#).expect("gemfile ruby")
});
static FLOOR_CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:>=|>|=|~>)?\s*v?(\d+)\.(\d+)(?:\.\d+)*(?:p\d+)?\s*$").expect("floor clause")
});
static SETUP_RUBY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^ruby/setup-ruby@").expect("setup ruby"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(v?)(\d+\.\d+)(?:\.\d+)?(?:p\d+)?(.*)$").expect("tag version"));
static RELEASE_OF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:ruby-)?(\d+)\.(\d+)").expect("ruby release"));
static RUBY_VERSION_BODY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*ruby\s+(\S+)\s*$").expect("ruby version body"));
static ALIGN_TOOL_VERSIONS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*ruby\s+)([^\s#]+)(\s*(?:#.*)?)$").expect("align tools"));
static ALIGN_GEMFILE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"^(\s*ruby\s+)(["'])([^"']*)\2(\s*(?:#.*)?)$"#).expect("align gemfile")
});
static ALIGN_SETUP_RUBY: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"^(\s*(?:-\s*)?ruby-version\s*:\s*)(["']?)([^"'\s#]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup ruby")
});

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    if name == ".ruby-version" {
        return Some("ruby-version");
    }
    if name == ".tool-versions" {
        return Some("tool-versions");
    }
    if name == "Gemfile" {
        return Some("gemfile");
    }
    if name == "Gemfile.lock" {
        return Some("gemfile-lock");
    }
    if name.ends_with(".gemspec") {
        return Some("gemspec");
    }
    if DOCKERFILE_NAME.is_match(name) {
        return Some("dockerfile");
    }
    if name == ".gitlab-ci.yml" {
        return Some("gitlab");
    }
    if name == "config.yml" && path_basename(directory) == ".circleci" {
        return Some("circleci");
    }
    if WORKFLOW_NAME.is_match(name)
        && path_basename(directory) == "workflows"
        && path_basename(&posix_dirname(directory)) == ".github"
    {
        return Some("workflow");
    }
    None
}

fn ruby_files(root: &str) -> Vec<(&'static str, String)> {
    walk_files(root, SKIPPED_DIRECTORIES, &file_kind)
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
    let captures = RELEASE_OF.captures(js_trim(value))?;
    let major = normalize_number(captures.get(1)?.as_str());
    let minor = normalize_number(captures.get(2)?.as_str());
    Some(format!("{major}.{minor}"))
}

fn floor_release(value: &str) -> Option<String> {
    for clause in value.split(',') {
        if let Some(captures) = FLOOR_CLAUSE.captures(clause) {
            let major = normalize_number(captures.get(1)?.as_str());
            let minor = normalize_number(captures.get(2)?.as_str());
            return Some(format!("{major}.{minor}"));
        }
    }
    None
}

fn make_pin(
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    kind: PinKind,
    release: Option<String>,
    unresolved: Option<String>,
) -> RuntimePin {
    let mut pin = RuntimePin::new(path, line, source, raw, kind);
    if let Some(release) = release {
        pin.release = Some(release);
    } else {
        pin.unresolved = Some(
            unresolved
                .unwrap_or_else(|| format!("\"{raw}\" does not name a Ruby major.minor release")),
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

fn first_is_whitespace(line: &str) -> bool {
    line.chars().next().is_some_and(js_is_whitespace)
}

fn collect_ruby_version(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    let declarations = parse_ruby_version(contents);
    if !declarations.is_empty() {
        for declaration in declarations {
            let value = json_str(&declaration, "value");
            pins.push(make_pin(
                path,
                json_line(&declaration),
                SOURCE_RUBY_VERSION,
                value,
                PinKind::Pin,
                release_of(value),
                None,
            ));
        }
        return;
    }
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let value = js_trim(raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        let release = if PINNED_RUBY_VERSION.is_match(value) {
            release_of(value)
        } else {
            None
        };
        pins.push(make_pin(
            path,
            index + 1,
            SOURCE_RUBY_VERSION,
            value,
            PinKind::Pin,
            release,
            Some(format!(
                "\"{value}\" is not a single Ruby version Offing reads"
            )),
        ));
    }
}

fn collect_tool_versions(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) -> CoreResult<()> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(());
    }
    let mut by_line: HashMap<usize, Vec<String>> = HashMap::new();
    for declaration in parse_tool_versions(contents)? {
        by_line
            .entry(json_line(&declaration))
            .or_default()
            .push(json_str(&declaration, "value").to_owned());
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let before = cut_comment(raw_line);
        let text = js_trim(before);
        if text.is_empty() {
            continue;
        }
        let fields: Vec<&str> = text
            .split(js_is_whitespace)
            .filter(|f| !f.is_empty())
            .collect();
        if fields.first().copied() != Some("ruby") || fields.len() < 2 {
            continue;
        }
        if let Some(parsed) = by_line.get(&(index + 1)) {
            for value in parsed {
                pins.push(make_pin(
                    path,
                    index + 1,
                    SOURCE_TOOL_VERSIONS,
                    value,
                    PinKind::Pin,
                    release_of(value),
                    None,
                ));
            }
            continue;
        }
        for value in &fields[1..] {
            let release = if PINNED_RUBY_VERSION.is_match(value) {
                release_of(value)
            } else {
                None
            };
            pins.push(make_pin(
                path,
                index + 1,
                SOURCE_TOOL_VERSIONS,
                value,
                PinKind::Pin,
                release,
                Some(format!("\"{value}\" is not a Ruby version Offing reads")),
            ));
        }
    }
    Ok(())
}

fn collect_gemfile(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for declaration in parse_gemfile(contents) {
        if json_str(&declaration, "kind") != "ruby" {
            continue;
        }
        let value = json_str(&declaration, "value");
        pins.push(make_pin(
            path,
            json_line(&declaration),
            SOURCE_GEMFILE,
            value,
            PinKind::Pin,
            release_of(value),
            None,
        ));
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let Ok(Some(captures)) = GEMFILE_RUBY.captures(raw_line) else {
            continue;
        };
        let value = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        if value.is_empty()
            || PINNED_RUBY_VERSION.is_match(value)
            || value.contains("#{")
            || value.contains("${")
        {
            continue;
        }
        pins.push(make_pin(
            path,
            index + 1,
            SOURCE_GEMFILE,
            value,
            PinKind::Floor,
            floor_release(value),
            Some(format!("\"{value}\" does not state a minimum Ruby release")),
        ));
    }
}

fn collect_gemfile_lock(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    let declarations: Vec<Value> = parse_gemfile_lock(contents)
        .into_iter()
        .filter(|item| json_str(item, "kind") == "ruby")
        .collect();
    if !declarations.is_empty() {
        for declaration in declarations {
            let value = json_str(&declaration, "value");
            pins.push(make_pin(
                path,
                json_line(&declaration),
                SOURCE_GEMFILE_LOCK,
                value,
                PinKind::Pin,
                release_of(value),
                None,
            ));
        }
        return;
    }
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    let mut section = String::new();
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        if !raw_line.is_empty() && !first_is_whitespace(raw_line) {
            section = js_trim(raw_line).to_owned();
            continue;
        }
        if section != "RUBY VERSION" {
            continue;
        }
        let Some(captures) = RUBY_VERSION_BODY.captures(raw_line) else {
            continue;
        };
        let value = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        if value.is_empty() {
            continue;
        }
        pins.push(make_pin(
            path,
            index + 1,
            SOURCE_GEMFILE_LOCK,
            value,
            PinKind::Pin,
            release_of(value),
            Some(format!("\"{value}\" is not a Ruby version Offing reads")),
        ));
    }
}

fn collect_gemspec(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    for declaration in parse_gemspec(contents) {
        pins.push(make_pin(
            path,
            declaration.line,
            SOURCE_GEMSPEC,
            &declaration.value,
            PinKind::Floor,
            floor_release(&declaration.value),
            Some(format!(
                "\"{}\" does not state a minimum Ruby release",
                declaration.value
            )),
        ));
    }
}

fn is_ruby_image(image: &ImageReference) -> bool {
    image.registry == "docker.io"
        && (image.repository == "library/ruby" || image.repository == "cimg/ruby")
}

fn image_pins(
    references: &[(String, usize)],
    source: &str,
    path: &str,
    pins: &mut Vec<RuntimePin>,
) {
    for (value, line) in references {
        let Some(image) = parse_image_ref(value) else {
            continue;
        };
        if !is_ruby_image(&image) {
            continue;
        }
        match image.tag.as_deref() {
            None => pins.push(make_pin(
                path,
                *line,
                source,
                value,
                PinKind::Pin,
                None,
                Some("the image reference has no tag".to_owned()),
            )),
            Some(tag) => pins.push(make_pin(
                path,
                *line,
                source,
                tag,
                PinKind::Pin,
                release_of(tag),
                Some(format!(
                    "\"{tag}\" does not name a Ruby major.minor release"
                )),
            )),
        }
    }
}

fn collect_dockerfile(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    for declaration in parse_dockerfile(contents) {
        match declaration {
            DockerfileDeclaration::Image { value, line } => {
                let Some(image) = parse_image_ref(&value) else {
                    continue;
                };
                if !is_ruby_image(&image) {
                    continue;
                }
                match image.tag.as_deref() {
                    None => pins.push(make_pin(
                        path,
                        line,
                        SOURCE_DOCKERFILE_FROM,
                        &value,
                        PinKind::Pin,
                        None,
                        Some("the image reference has no tag".to_owned()),
                    )),
                    Some(tag) => pins.push(make_pin(
                        path,
                        line,
                        SOURCE_DOCKERFILE_FROM,
                        tag,
                        PinKind::Pin,
                        release_of(tag),
                        Some(format!(
                            "\"{tag}\" does not name a Ruby major.minor release"
                        )),
                    )),
                }
            }
            DockerfileDeclaration::Runtime {
                runtime,
                value,
                line,
            } if runtime == "ruby" => {
                pins.push(make_pin(
                    path,
                    line,
                    SOURCE_DOCKERFILE_RUN,
                    &value,
                    PinKind::Pin,
                    release_of(&value),
                    None,
                ));
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupRubyVersion {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

fn add_setup_ruby_version(
    versions: &mut Vec<SetupRubyVersion>,
    node: &Node,
    group: Option<String>,
) {
    let Some(value) = node_text(node) else {
        return;
    };
    if value.is_empty() {
        return;
    }
    versions.push(SetupRubyVersion {
        expression: value.contains("${{"),
        value,
        line: node.line,
        group,
    });
}

fn append_ruby_versions_of_step(
    versions: &mut Vec<SetupRubyVersion>,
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
    if !SETUP_RUBY.is_match(uses) {
        return;
    }
    let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
        return;
    };
    let Some(version) = map_node(inputs, "ruby-version").filter(|node| node.is_scalar()) else {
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
    let Some(list) = list.filter(|node| node.is_seq()) else {
        add_setup_ruby_version(versions, version, None);
        return;
    };
    let key = key.unwrap_or_default();
    let group = format!("matrix:{key}@{}", list.line);
    for item in list.seq_items().unwrap_or(&[]) {
        add_setup_ruby_version(versions, item, Some(group.clone()));
    }
}

/// Read the `ruby-version` values of `ruby/setup-ruby` steps in one workflow.
pub fn setup_ruby_versions(contents: &str) -> Vec<SetupRubyVersion> {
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
                append_ruby_versions_of_step(&mut versions, step, matrix);
            }
        }
    }
    versions
}

fn collect_workflow(contents: &str, path: &str, pins: &mut Vec<RuntimePin>) {
    for entry in setup_ruby_versions(contents) {
        if entry.expression {
            pins.push(make_pin(
                path,
                entry.line,
                SOURCE_SETUP_RUBY,
                &entry.value,
                PinKind::Pin,
                None,
                Some(format!(
                    "\"{}\" is an expression, which Offing does not evaluate",
                    entry.value
                )),
            ));
            continue;
        }
        let mut pin = make_pin(
            path,
            entry.line,
            SOURCE_SETUP_RUBY,
            &entry.value,
            PinKind::Pin,
            release_of(&entry.value),
            None,
        );
        if let Some(group) = entry.group {
            pin.group = Some(format!("{path}:{group}"));
        }
        pins.push(pin);
    }
}

fn align_tag(tag: &str, release: &str) -> Option<String> {
    let captures = TAG_VERSION.captures(tag)?;
    Some(format!(
        "{}{release}{}",
        captures.get(1)?.as_str(),
        captures.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if line_text.contains("@sha256:") {
        return None;
    }
    let tag = align_tag(&pin.raw, release)?;
    let needle = format!(":{}", pin.raw);
    let at = line_text.find(&needle)?;
    Some(format!(
        "{}:{}{}",
        &line_text[..at],
        tag,
        &line_text[at + 1 + pin.raw.len()..]
    ))
}

fn align_ruby_version_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let value = js_trim(line_text);
    if value != pin.raw {
        return None;
    }
    let prefix = if value.starts_with("ruby-") {
        "ruby-"
    } else {
        ""
    };
    let trimmed_start = crate::port::drift::types::js_trim_start(line_text);
    let indent = &line_text[..line_text.len() - trimmed_start.len()];
    Some(format!("{indent}{prefix}{release}"))
}

fn align_tool_versions_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_TOOL_VERSIONS.captures(line_text)?;
    Some(format!(
        "{}{}{}",
        found.get(1)?.as_str(),
        release,
        found.get(3).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_gemfile_line(_pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let found = ALIGN_GEMFILE.captures(line_text).ok().flatten()?;
    let quote = found.get(2)?.as_str();
    Some(format!(
        "{}{quote}{release}{quote}{}",
        found.get(1)?.as_str(),
        found.get(4).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_dockerfile_run_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    let at = line_text.find(&pin.raw)?;
    Some(format!(
        "{}{release}{}",
        &line_text[..at],
        &line_text[at + pin.raw.len()..]
    ))
}

fn align_setup_ruby_line(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.raw.contains("${{") {
        return None;
    }
    let found = ALIGN_SETUP_RUBY.captures(line_text).ok().flatten()?;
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
    if matches!(
        pin.source.as_str(),
        SOURCE_DOCKERFILE_FROM | SOURCE_GITLAB | SOURCE_CIRCLECI
    ) {
        return align_image(pin, line_text, release);
    }
    match pin.source.as_str() {
        SOURCE_RUBY_VERSION => align_ruby_version_line(pin, line_text, release),
        SOURCE_TOOL_VERSIONS => align_tool_versions_line(pin, line_text, release),
        SOURCE_GEMFILE => align_gemfile_line(pin, line_text, release),
        SOURCE_DOCKERFILE_RUN => align_dockerfile_run_line(pin, line_text, release),
        SOURCE_SETUP_RUBY => align_setup_ruby_line(pin, line_text, release),
        _ => None,
    }
}

pub fn collect(root: &str) -> CoreResult<Vec<RuntimePin>> {
    let mut pins = Vec::new();
    for (kind, file) in ruby_files(root) {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        match kind {
            "ruby-version" => collect_ruby_version(&contents, &path, &mut pins),
            "tool-versions" => collect_tool_versions(&contents, &path, &mut pins)?,
            "gemfile" => collect_gemfile(&contents, &path, &mut pins),
            "gemfile-lock" => collect_gemfile_lock(&contents, &path, &mut pins),
            "gemspec" => collect_gemspec(&contents, &path, &mut pins),
            "dockerfile" => collect_dockerfile(&contents, &path, &mut pins),
            "gitlab" => {
                let references: Vec<(String, usize)> = gitlab_references(&contents)
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins(&references, SOURCE_GITLAB, &path, &mut pins);
            }
            "circleci" => {
                let references: Vec<(String, usize)> = parse_circleci(&contents)
                    .declarations
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins(&references, SOURCE_CIRCLECI, &path, &mut pins);
            }
            _ => collect_workflow(&contents, &path, &mut pins),
        }
    }
    Ok(pins)
}

pub const RUBY_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "ruby",
    collect,
    align: Some(align),
};

pub fn ruby_drift_collector() -> DriftCollector {
    RUBY_DRIFT_COLLECTOR
}

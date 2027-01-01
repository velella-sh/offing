//! Port of `src/drift/elixir.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::detectors::ci_images::parse_circleci::parse_circleci;
use crate::port::detectors::ci_images::parse_gitlab_ci::gitlab_references;
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileDeclaration, parse_dockerfile,
};
use crate::port::detectors::elixir::parse_elixir_runtime::{
    MAXIMUM_INPUT_BYTES, elixir_version, otp_from_elixir_pin,
};
use crate::port::detectors::elixir::parse_mix_exs::parse_mix_exs;
use crate::port::detectors::github_actions_matrix::{Node, Scalar, ScalarValue};
use crate::port::drift::types::{
    DriftCollector, ImageReference, PinKind, Resolved, RuntimePin, js_is_whitespace, js_trim,
    json_line, json_str, map_node, node_text, parse_image_ref, path_basename, posix_dirname,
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
    "deps",
    "_build",
    ".elixir_ls",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const SOURCE_ELIXIR_VERSION: &str = ".elixir-version";
const SOURCE_TOOL_VERSIONS: &str = ".tool-versions";
const SOURCE_MIX_EXS: &str = "mix.exs elixir";
const SOURCE_SETUP_ELIXIR: &str = "GitHub Actions erlef/setup-beam elixir-version";
const SOURCE_SETUP_OTP: &str = "GitHub Actions erlef/setup-beam otp-version";
const SOURCE_SETUP_ELIXIR_MATRIX: &str = "setup-beam elixir matrix";
const SOURCE_SETUP_OTP_MATRIX: &str = "setup-beam otp matrix";
const SOURCE_GITLAB: &str = "GitLab CI image";
const SOURCE_CIRCLECI: &str = "CircleCI image";

static DOCKERFILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$",
    )
    .expect("dockerfile")
});
static WORKFLOW_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.ya?ml$").expect("workflow"));
static SETUP_BEAM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^erlef/setup-beam@").expect("setup beam"));
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$").expect("matrix reference")
});
static PINNED_ELIXIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)?(?:-otp-[1-9][0-9]*)?$").expect("pinned elixir")
});
static PINNED_ERLANG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9][0-9]*(?:\.[0-9]+)?(?:\.[0-9]+)?$").expect("pinned erlang")
});
static ELIXIR_IMAGE_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([1-9][0-9]*\.[0-9]+(?:\.\d+)*)(?:(-otp-)([1-9][0-9]*(?:\.\d+)*))?((?:[-+][0-9A-Za-z._-]+)?)$")
        .expect("elixir image tag")
});
static HEXPM_IMAGE_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([1-9][0-9]*\.[0-9]+(?:\.\d+)*)-erlang-([1-9][0-9]*(?:\.\d+)*)(?:-[0-9A-Za-z][0-9A-Za-z._-]*)?$")
        .expect("hexpm image tag")
});
static FLOOR_BOUND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:~>|>=|==|>)\s*([1-9][0-9]*)\.([0-9]+)").expect("floor bound"));
static OTP_INPUT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:OTP-)?([1-9][0-9]*(?:\.\d+)*)$").expect("otp input"));
static OTP_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"-otp-[1-9][0-9]*(?:\.\d+)*$").expect("otp suffix"));
static ALIGN_ELIXIR_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)(\S+)(\s*(?:#.*)?)$").expect("align elixir version"));
static ALIGN_TOOL_ELIXIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*elixir\s+)([^\s#]+)(\s*(?:#.*)?)$").expect("align elixir"));
static ALIGN_TOOL_ERLANG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*erlang\s+)([^\s#]+)(\s*(?:#.*)?)$").expect("align erlang"));
static ALIGN_OTP_TOOL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\s*elixir\s+)(\S+?)(-otp-)([1-9][0-9]*(?:\.\d+)*)(\s*(?:#.*)?)$")
        .expect("align otp tool")
});
static ALIGN_OTP_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\s*)(\S+?)(-otp-)([1-9][0-9]*(?:\.\d+)*)(\s*(?:#.*)?)$")
        .expect("align otp version")
});
static ALIGN_SETUP_ELIXIR: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"^(\s*(?:-\s*)?elixir-version\s*:\s*)(["']?)([^"'\s#]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup elixir")
});
static ALIGN_SETUP_OTP: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"^(\s*(?:-\s*)?otp-version\s*:\s*)(["']?)([^"'\s#]+)\2(\s*(?:#.*)?)$"#)
        .expect("align setup otp")
});

struct Pins {
    elixir: Vec<RuntimePin>,
    erlang: Vec<RuntimePin>,
}

fn file_kind(name: &str, directory: &str) -> Option<&'static str> {
    if name == ".elixir-version" {
        Some("elixir-version")
    } else if name == ".tool-versions" {
        Some("tool-versions")
    } else if name == "mix.exs" {
        Some("mix")
    } else if DOCKERFILE_NAME.is_match(name) {
        Some("dockerfile")
    } else if name == ".gitlab-ci.yml" {
        Some("gitlab")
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

fn major_minor(version: &str) -> Option<String> {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() >= 2 {
        Some(format!("{}.{}", parts[0], parts[1]))
    } else {
        None
    }
}

fn elixir_release_of(value: &str) -> Option<String> {
    if !PINNED_ELIXIR.is_match(value) {
        return None;
    }
    major_minor(&elixir_version(value))
}

fn erlang_release_of(value: &str) -> Option<String> {
    if !PINNED_ERLANG.is_match(value) {
        return None;
    }
    value.split('.').next().map(str::to_owned)
}

fn otp_input_release_of(value: &str) -> Option<String> {
    let captures = OTP_INPUT.captures(js_trim(value))?;
    captures
        .get(1)?
        .as_str()
        .split('.')
        .next()
        .map(str::to_owned)
}

fn floor_release(value: &str) -> Option<String> {
    if let Some(captures) = FLOOR_BOUND.captures(value) {
        return Some(format!(
            "{}.{}",
            captures.get(1)?.as_str(),
            captures.get(2)?.as_str()
        ));
    }
    elixir_release_of(value)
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
    resolved.apply_to(&mut pin);
    pin
}

fn otp_suffix(value: &str) -> String {
    OTP_SUFFIX
        .find(value)
        .map(|found| found.as_str().to_owned())
        .unwrap_or_default()
}

fn push_otp_derived(
    path: &str,
    line: usize,
    source: &str,
    raw: &str,
    otp_major: Option<String>,
    pins: &mut Pins,
) {
    if let Some(otp_major) = otp_major {
        pins.erlang.push(make_pin(
            path,
            line,
            source,
            raw,
            PinKind::Pin,
            Resolved::release(otp_major),
            None,
        ));
    }
}

fn split_tool_fields(line: &str) -> Vec<&str> {
    let text = js_trim(match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    });
    if text.is_empty() {
        return vec![""];
    }
    text.split(js_is_whitespace)
        .filter(|field| !field.is_empty())
        .collect()
}

fn collect_elixir_version(contents: &str, path: &str, pins: &mut Pins) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let value = js_trim(raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        let resolved = match elixir_release_of(value) {
            Some(release) => Resolved::release(release),
            None => {
                Resolved::unresolved(format!("\"{value}\" is not an Elixir version Offing reads"))
            }
        };
        pins.elixir.push(make_pin(
            path,
            index + 1,
            SOURCE_ELIXIR_VERSION,
            value,
            PinKind::Pin,
            resolved,
            None,
        ));
        push_otp_derived(
            path,
            index + 1,
            SOURCE_ELIXIR_VERSION,
            value,
            otp_from_elixir_pin(value),
            pins,
        );
    }
}

fn collect_tool_versions(contents: &str, path: &str, pins: &mut Pins) {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return;
    }
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        let fields = split_tool_fields(raw_line);
        let line = index + 1;
        match fields[0] {
            "elixir" => {
                for value in &fields[1..] {
                    let resolved = match elixir_release_of(value) {
                        Some(release) => Resolved::release(release),
                        None => Resolved::unresolved(format!(
                            "\"{value}\" is not an Elixir version Offing reads"
                        )),
                    };
                    pins.elixir.push(make_pin(
                        path,
                        line,
                        SOURCE_TOOL_VERSIONS,
                        value,
                        PinKind::Pin,
                        resolved,
                        None,
                    ));
                    push_otp_derived(
                        path,
                        line,
                        SOURCE_TOOL_VERSIONS,
                        value,
                        otp_from_elixir_pin(value),
                        pins,
                    );
                }
            }
            "erlang" => {
                for value in &fields[1..] {
                    let resolved = match erlang_release_of(value) {
                        Some(release) => Resolved::release(release),
                        None => Resolved::unresolved(format!(
                            "\"{value}\" is not an Erlang/OTP version Offing reads"
                        )),
                    };
                    pins.erlang.push(make_pin(
                        path,
                        line,
                        SOURCE_TOOL_VERSIONS,
                        value,
                        PinKind::Pin,
                        resolved,
                        None,
                    ));
                }
            }
            _ => {}
        }
    }
}

fn collect_mix_exs(contents: &str, path: &str, pins: &mut Pins) -> CoreResult<()> {
    for declaration in parse_mix_exs(contents)? {
        if json_str(&declaration, "kind") != "elixir" {
            continue;
        }
        let value = json_str(&declaration, "value");
        let resolved = match floor_release(value) {
            Some(release) => Resolved::release(release),
            None => Resolved::unresolved(format!("\"{value}\" states no minimum Elixir release")),
        };
        pins.elixir.push(make_pin(
            path,
            json_line(&declaration),
            SOURCE_MIX_EXS,
            value,
            PinKind::Floor,
            resolved,
            None,
        ));
    }
    Ok(())
}

fn is_elixir_image(image: &ImageReference) -> bool {
    image.registry == "docker.io"
        && (image.repository == "library/elixir" || image.repository == "hexpm/elixir")
}

fn captured_elixir_release(version: Option<&str>, tag: &str) -> Resolved {
    let release = version.and_then(major_minor);
    match release {
        Some(release) => Resolved::release(release),
        None => Resolved::unresolved(format!("\"{tag}\" does not name an Elixir release")),
    }
}

fn image_pins(value: &str, line: usize, source: &str, path: &str, pins: &mut Pins) {
    let Some(image) = parse_image_ref(value) else {
        return;
    };
    if !is_elixir_image(&image) {
        return;
    }
    let Some(tag) = image.tag.as_deref() else {
        let mut pin = RuntimePin::new(path, line, source, value, PinKind::Pin);
        pin.unresolved = Some("the image reference has no tag".to_owned());
        pins.elixir.push(pin);
        return;
    };
    if image.repository == "hexpm/elixir" {
        let Some(captures) = HEXPM_IMAGE_TAG.captures(tag) else {
            pins.elixir.push(make_pin(
                path,
                line,
                source,
                tag,
                PinKind::Pin,
                Resolved::unresolved(format!("\"{tag}\" is not a hexpm/elixir tag Offing reads")),
                None,
            ));
            return;
        };
        pins.elixir.push(make_pin(
            path,
            line,
            source,
            tag,
            PinKind::Pin,
            captured_elixir_release(captures.get(1).map(|m| m.as_str()), tag),
            None,
        ));
        let otp = captures
            .get(2)
            .and_then(|m| m.as_str().split('.').next())
            .map(str::to_owned);
        push_otp_derived(path, line, source, tag, otp, pins);
        return;
    }
    let Some(captures) = ELIXIR_IMAGE_TAG.captures(tag) else {
        pins.elixir.push(make_pin(
            path,
            line,
            source,
            tag,
            PinKind::Pin,
            Resolved::unresolved(format!("\"{tag}\" does not name an Elixir release")),
            None,
        ));
        return;
    };
    pins.elixir.push(make_pin(
        path,
        line,
        source,
        tag,
        PinKind::Pin,
        captured_elixir_release(captures.get(1).map(|m| m.as_str()), tag),
        None,
    ));
    let otp = captures
        .get(3)
        .and_then(|m| m.as_str().split('.').next())
        .map(str::to_owned);
    push_otp_derived(path, line, source, tag, otp, pins);
}

fn collect_dockerfile(contents: &str, path: &str, pins: &mut Pins) {
    let name = path_basename(path);
    for declaration in parse_dockerfile(contents) {
        if let DockerfileDeclaration::Image { value, line } = declaration {
            image_pins(&value, line, &format!("{name} FROM"), path, pins);
        }
    }
}

fn image_pins_all(references: &[(String, usize)], source: &str, path: &str, pins: &mut Pins) {
    for (value, line) in references {
        image_pins(value, *line, source, path, pins);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SetupBeamInput {
    input: &'static str,
    value: String,
    line: usize,
    expression: bool,
    matrix: bool,
}

fn read_setup_beam_input(
    inputs: &Node,
    name: &'static str,
    matrix: Option<&Node>,
    found: &mut Vec<SetupBeamInput>,
) {
    let Some(node) = map_node(inputs, name).filter(|node| node.is_scalar()) else {
        return;
    };
    let key = match node.scalar() {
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
    let add = |item: &Node, is_matrix: bool, found: &mut Vec<SetupBeamInput>| {
        let Some(value) = node_text(item) else {
            return;
        };
        if value.is_empty() {
            return;
        }
        found.push(SetupBeamInput {
            input: name,
            expression: value.contains("${{"),
            value,
            line: item.line,
            matrix: is_matrix,
        });
    };
    if let Some(list) = list.filter(|node| node.is_seq()) {
        for item in list.seq_items().unwrap_or(&[]) {
            add(item, true, found);
        }
    } else {
        add(node, false, found);
    }
}

fn setup_beam_inputs(contents: &str) -> Vec<SetupBeamInput> {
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
    let mut found = Vec::new();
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
            if !step.is_map() {
                continue;
            }
            let Some(uses) = map_node(step, "uses").and_then(|node| match node.scalar() {
                Some(Scalar {
                    value: ScalarValue::String(text),
                    ..
                }) => Some(text.as_str()),
                _ => None,
            }) else {
                continue;
            };
            if !SETUP_BEAM.is_match(uses) {
                continue;
            }
            let Some(inputs) = map_node(step, "with").filter(|node| node.is_map()) else {
                continue;
            };
            read_setup_beam_input(inputs, "elixir-version", matrix, &mut found);
            read_setup_beam_input(inputs, "otp-version", matrix, &mut found);
        }
    }
    found
}

fn elixir_resolved(value: &str) -> Resolved {
    match elixir_release_of(value) {
        Some(release) => Resolved::release(release),
        None => Resolved::unresolved(format!("\"{value}\" is not an Elixir version Offing reads")),
    }
}

fn otp_version_resolved(value: &str) -> Resolved {
    match otp_input_release_of(value) {
        Some(release) => Resolved::release(release),
        None => Resolved::unresolved(format!(
            "\"{value}\" is not an Erlang/OTP version Offing reads"
        )),
    }
}

fn collect_workflow(contents: &str, path: &str, pins: &mut Pins) {
    for entry in setup_beam_inputs(contents) {
        let is_elixir = entry.input == "elixir-version";
        let source = if is_elixir {
            SOURCE_SETUP_ELIXIR
        } else {
            SOURCE_SETUP_OTP
        };
        let matrix_source = if is_elixir {
            SOURCE_SETUP_ELIXIR_MATRIX
        } else {
            SOURCE_SETUP_OTP_MATRIX
        };
        let resolved = if entry.expression {
            Resolved::unresolved(format!(
                "\"{}\" is an expression, which Offing does not evaluate",
                entry.value
            ))
        } else if is_elixir {
            elixir_resolved(&entry.value)
        } else {
            otp_version_resolved(&entry.value)
        };
        let pin = make_pin(
            path,
            entry.line,
            if entry.matrix { matrix_source } else { source },
            &entry.value,
            PinKind::Pin,
            resolved,
            entry.matrix.then(|| matrix_source.to_owned()),
        );
        if is_elixir {
            pins.elixir.push(pin);
        } else {
            pins.erlang.push(pin);
        }
    }
}

fn collect_all(root: &str) -> CoreResult<Pins> {
    let mut pins = Pins {
        elixir: Vec::new(),
        erlang: Vec::new(),
    };
    for (kind, file) in walk_files(root, SKIPPED_DIRECTORIES, &file_kind) {
        let Some(contents) = read_text_optional(&file) else {
            continue;
        };
        let path = relative_posix(root, &file)?;
        match kind {
            "elixir-version" => collect_elixir_version(&contents, &path, &mut pins),
            "tool-versions" => collect_tool_versions(&contents, &path, &mut pins),
            "mix" => collect_mix_exs(&contents, &path, &mut pins)?,
            "dockerfile" => collect_dockerfile(&contents, &path, &mut pins),
            "workflow" => collect_workflow(&contents, &path, &mut pins),
            "gitlab" => {
                let items: Vec<(String, usize)> = gitlab_references(&contents)
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins_all(&items, SOURCE_GITLAB, &path, &mut pins);
            }
            _ => {
                let items: Vec<(String, usize)> = parse_circleci(&contents)
                    .declarations
                    .into_iter()
                    .map(|item| (item.value, item.line))
                    .collect();
                image_pins_all(&items, SOURCE_CIRCLECI, &path, &mut pins);
            }
        }
    }
    Ok(pins)
}

fn align_image_tag(pin: &RuntimePin, line_text: &str, new_tag: &str) -> Option<String> {
    if line_text.contains("@sha256:") {
        return None;
    }
    let at = line_text.find(&format!(":{}", pin.raw))?;
    Some(format!(
        "{}:{new_tag}{}",
        &line_text[..at],
        &line_text[at + 1 + pin.raw.len()..]
    ))
}

fn is_image_source(source: &str) -> bool {
    source.ends_with(" FROM") || source == SOURCE_GITLAB || source == SOURCE_CIRCLECI
}

fn align_elixir_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.raw.contains("-erlang-") {
        return None;
    }
    let captures = ELIXIR_IMAGE_TAG.captures(&pin.raw)?;
    captures.get(1)?;
    let new_tag = format!(
        "{release}{}{}{}",
        captures.get(2).map(|m| m.as_str()).unwrap_or(""),
        captures.get(3).map(|m| m.as_str()).unwrap_or(""),
        captures.get(4).map(|m| m.as_str()).unwrap_or("")
    );
    align_image_tag(pin, line_text, &new_tag)
}

fn align_erlang_image(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.raw.contains("-erlang-") {
        return None;
    }
    let captures = ELIXIR_IMAGE_TAG.captures(&pin.raw)?;
    let g1 = captures.get(1)?.as_str();
    let g2 = captures.get(2)?.as_str();
    captures.get(3)?;
    let g4 = captures.get(4).map(|m| m.as_str()).unwrap_or("");
    let new_tag = format!("{g1}{g2}{release}{g4}");
    align_image_tag(pin, line_text, &new_tag)
}

fn align_elixir(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind == PinKind::Floor {
        return None;
    }
    let parts: Vec<&str> = release.split('.').collect();
    if parts.len() != 2
        || parts
            .iter()
            .any(|part| part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    if pin.source == SOURCE_ELIXIR_VERSION {
        let found = ALIGN_ELIXIR_VERSION.captures(line_text)?;
        if found.get(2)?.as_str() != pin.raw {
            return None;
        }
        return Some(format!(
            "{}{release}{}{}",
            found.get(1)?.as_str(),
            otp_suffix(&pin.raw),
            found.get(3).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if pin.source == SOURCE_TOOL_VERSIONS {
        let found = ALIGN_TOOL_ELIXIR.captures(line_text)?;
        if found.get(2)?.as_str() != pin.raw {
            return None;
        }
        return Some(format!(
            "{}{release}{}{}",
            found.get(1)?.as_str(),
            otp_suffix(&pin.raw),
            found.get(3).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if pin.source == SOURCE_SETUP_ELIXIR {
        let found = ALIGN_SETUP_ELIXIR.captures(line_text).ok().flatten()?;
        if found.get(3)?.as_str() != pin.raw {
            return None;
        }
        let quote = found.get(2)?.as_str();
        return Some(format!(
            "{}{quote}{release}{quote}{}",
            found.get(1)?.as_str(),
            found.get(4).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if is_image_source(&pin.source) {
        return align_elixir_image(pin, line_text, release);
    }
    None
}

fn align_otp_suffix(
    pin: &RuntimePin,
    line_text: &str,
    release: &str,
    pattern: &Regex,
) -> Option<String> {
    let found = pattern.captures(line_text)?;
    let g2 = found.get(2)?.as_str();
    let g3 = found.get(3)?.as_str();
    let g4 = found.get(4)?.as_str();
    if format!("{g2}{g3}{g4}") != pin.raw {
        return None;
    }
    Some(format!(
        "{}{g2}{g3}{release}{}",
        found.get(1)?.as_str(),
        found.get(5).map(|m| m.as_str()).unwrap_or("")
    ))
}

fn align_erlang(pin: &RuntimePin, line_text: &str, release: &str) -> Option<String> {
    if pin.kind == PinKind::Floor
        || release.is_empty()
        || !release.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    if pin.source == SOURCE_TOOL_VERSIONS {
        if let Some(found) = ALIGN_TOOL_ERLANG.captures(line_text)
            && found.get(2).map(|m| m.as_str()) == Some(pin.raw.as_str())
        {
            return Some(format!(
                "{}{release}{}",
                found.get(1)?.as_str(),
                found.get(3).map(|m| m.as_str()).unwrap_or("")
            ));
        }
        return align_otp_suffix(pin, line_text, release, &ALIGN_OTP_TOOL);
    }
    if pin.source == SOURCE_ELIXIR_VERSION {
        return align_otp_suffix(pin, line_text, release, &ALIGN_OTP_VERSION);
    }
    if pin.source == SOURCE_SETUP_OTP {
        let found = ALIGN_SETUP_OTP.captures(line_text).ok().flatten()?;
        if found.get(3)?.as_str() != pin.raw {
            return None;
        }
        let quote = found.get(2)?.as_str();
        return Some(format!(
            "{}{quote}{release}{quote}{}",
            found.get(1)?.as_str(),
            found.get(4).map(|m| m.as_str()).unwrap_or("")
        ));
    }
    if is_image_source(&pin.source) {
        return align_erlang_image(pin, line_text, release);
    }
    None
}

pub fn collect_elixir(root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(collect_all(root)?.elixir)
}

pub fn collect_erlang(root: &str) -> CoreResult<Vec<RuntimePin>> {
    Ok(collect_all(root)?.erlang)
}

pub const ELIXIR_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "elixir",
    collect: collect_elixir,
    align: Some(align_elixir),
};

pub const ERLANG_DRIFT_COLLECTOR: DriftCollector = DriftCollector {
    runtime: "erlang",
    collect: collect_erlang,
    align: Some(align_erlang),
};

pub fn elixir_drift_collector() -> DriftCollector {
    ELIXIR_DRIFT_COLLECTOR
}

pub fn erlang_drift_collector() -> DriftCollector {
    ERLANG_DRIFT_COLLECTOR
}

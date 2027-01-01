//! Port of `src/detectors/container/image-lifecycle.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::required::{CoreResult, JsError};
use crate::port::verdict::{rule_covers, rule_overlaps};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageReference {
    pub registry: String,
    pub repository: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
}

pub fn reference_from_value(value: &Value) -> Option<ImageReference> {
    Some(ImageReference {
        registry: value.get("registry")?.as_str()?.to_owned(),
        repository: value.get("repository")?.as_str()?.to_owned(),
        tag: value.get("tag").and_then(Value::as_str).map(str::to_owned),
        digest: value
            .get("digest")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

pub fn image_reference(value: &str) -> Option<ImageReference> {
    parse_image_reference(value)
        .ok()
        .flatten()
        .as_ref()
        .and_then(reference_from_value)
}

static VARIANT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:alpine(?:\d+(?:\.\d+)*)?|slim|bookworm|bullseye|buster|stretch|trixie|jessie|jammy|noble|focal|oracle|oraclelinux\d*|debian|ubuntu|minimal)$").unwrap()
});
static DOTNET_VARIANT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:amd64|arm64v8|arm64|arm32v7|chiseled|extra|composite|distroless|cbl|mariner\d+(?:\.\d+)?|azurelinux\d+(?:\.\d+)?|nanoserver|windowsservercore|ltsc20\d\d|\d{4})$").unwrap()
});
static OTP_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"-otp-(\d+(?:\.\d+){0,3})(?:-|$)").unwrap());
static TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:-(.+))?$").unwrap());
static STRIP_OTP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^otp-([0-9])").unwrap());
static STRIP_DENO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:alpine|debian|ubuntu|distroless|bin)-").unwrap());

const MICROSOFT_REGISTRY: &str = "mcr.microsoft.com";
const DOTNET_IMAGES: [&str; 8] = [
    "dotnet/sdk",
    "dotnet/core/sdk",
    "dotnet/aspnet",
    "dotnet/core/aspnet",
    "dotnet/runtime",
    "dotnet/core/runtime",
    "dotnet/runtime-deps",
    "dotnet/core/runtime-deps",
];
const UNBOUNDED: &str = "999999";

struct RuntimeImage {
    file: &'static str,
    rules: &'static [(&'static str, &'static str)],
    strip_prefix: Option<&'static LazyLock<Regex>>,
    variant: Option<&'static LazyLock<Regex>>,
}

static DISTROLESS_VARIANT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^distroless$").unwrap());
static ELIXIR_VARIANT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:otp|\d+(?:\.\d+){0,3})$").unwrap());

fn runtime_images() -> Vec<(&'static str, RuntimeImage)> {
    vec![
        (
            "library/elixir",
            RuntimeImage {
                file: "registry/elixir.json",
                rules: &[
                    ("pkg:generic/elixir", "elixir.runtime."),
                    ("pkg:generic/erlang", "elixir.erlang."),
                ],
                strip_prefix: Some(&STRIP_OTP),
                variant: Some(&ELIXIR_VARIANT),
            },
        ),
        (
            "denoland/deno",
            RuntimeImage {
                file: "registry/deno.json",
                rules: &[("pkg:generic/deno", "deno.runtime.")],
                strip_prefix: Some(&STRIP_DENO),
                variant: Some(&DISTROLESS_VARIANT),
            },
        ),
        (
            "oven/bun",
            RuntimeImage {
                file: "registry/deno.json",
                rules: &[("pkg:generic/bun", "deno.bun.runtime.")],
                strip_prefix: None,
                variant: Some(&DISTROLESS_VARIANT),
            },
        ),
    ]
}

pub fn distro_codename_version(distro: &str, name: &str) -> Option<String> {
    if distro != "debian" && distro != "ubuntu" {
        return None;
    }
    let row = velella_ebb::image_variants::codename(distro, name)?;
    if row.get("codename").and_then(Value::as_str) != Some(name) {
        return None;
    }
    row.get("version")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

pub fn resolve_codename(repository: &str, tag: &str) -> String {
    let name = tag.split('-').next().unwrap_or("");
    let release = repository
        .strip_prefix("library/")
        .and_then(|distro| distro_codename_version(distro, name));
    match release {
        Some(release) => tag.replacen(name, &release, 1),
        None => tag.to_owned(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagClass {
    Versions {
        lowest: String,
        highest: String,
        version: String,
    },
    Unclassified {
        reason: String,
    },
}

pub fn classify_tag(
    tag: Option<&str>,
    digest: Option<&str>,
    extra_variant: Option<&Regex>,
    display_tag: Option<&str>,
) -> TagClass {
    let Some(tag) = tag else {
        return TagClass::Unclassified {
            reason: if digest.is_some() {
                "the image is pinned by digest only, with no tag naming a release line".to_owned()
            } else {
                "the image has no tag, so it follows the latest release".to_owned()
            },
        };
    };
    let Some(captures) = TAG_VERSION.captures(tag) else {
        return TagClass::Unclassified {
            reason: format!(
                "the tag \"{}\" does not name a release line",
                display_tag.unwrap_or(tag)
            ),
        };
    };
    let major = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    let minor = captures.get(2).map(|m| m.as_str());
    let patch = captures.get(3).map(|m| m.as_str());
    let suffix = captures.get(4).map(|m| m.as_str());
    if let Some(suffix) = suffix
        && !suffix.split('-').all(|part| {
            VARIANT.is_match(part) || extra_variant.is_some_and(|regex| regex.is_match(part))
        })
    {
        return TagClass::Unclassified {
            reason: format!(
                "the tag \"{}\" has a suffix Offing does not recognize",
                display_tag.unwrap_or(tag)
            ),
        };
    }
    let lowest = format!("{major}.{}.{}", minor.unwrap_or("0"), patch.unwrap_or("0"));
    let highest = format!(
        "{major}.{}.{}",
        minor.unwrap_or(UNBOUNDED),
        patch.unwrap_or(UNBOUNDED)
    );
    let version = [Some(major), minor, patch]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(".");
    TagClass::Versions {
        lowest,
        highest,
        version,
    }
}

fn tag_variant(image: &ImageReference) -> Option<&'static Regex> {
    if image.registry == MICROSOFT_REGISTRY && DOTNET_IMAGES.contains(&image.repository.as_str()) {
        return Some(&DOTNET_VARIANT);
    }
    if image.registry != "docker.io" {
        return None;
    }
    runtime_images()
        .into_iter()
        .find(|(repo, _)| *repo == image.repository)
        .and_then(|(_, config)| config.variant.map(|regex| &**regex))
}

fn runtime_tag(image: &ImageReference, tag: &str) -> String {
    if image.registry != "docker.io" {
        return tag.to_owned();
    }
    let Some((_, config)) = runtime_images()
        .into_iter()
        .find(|(repo, _)| *repo == image.repository)
    else {
        return tag.to_owned();
    };
    match config.strip_prefix {
        Some(regex) => regex.replace(tag, "$1").into_owned(),
        None => tag.to_owned(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionBounds {
    pub lowest: String,
    pub highest: String,
    pub version: String,
}

pub fn otp_bounds(tag: &str) -> Option<VersionBounds> {
    let captures = OTP_SUFFIX.captures(tag)?;
    let raw = captures.get(1)?.as_str();
    let parts: Vec<&str> = raw.split('.').take(3).collect();
    let major = *parts.first()?;
    let minor = parts.get(1).copied();
    let patch = parts.get(2).copied();
    Some(VersionBounds {
        version: parts.join("."),
        lowest: format!("{major}.{}.{}", minor.unwrap_or("0"), patch.unwrap_or("0")),
        highest: format!(
            "{major}.{}.{}",
            minor.unwrap_or(UNBOUNDED),
            patch.unwrap_or(UNBOUNDED)
        ),
    })
}

fn rules_by_repository(rules: &[Value]) -> HashMap<String, Vec<Value>> {
    let mut map: HashMap<String, Vec<Value>> = HashMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let repository = purl.strip_prefix("pkg:docker/").unwrap_or(purl);
        map.entry(repository.to_owned())
            .or_default()
            .push(rule.clone());
    }
    map
}

#[derive(Clone, Debug, Default)]
pub struct ImageRules {
    pub all: Vec<Value>,
    pub rules: HashMap<String, Vec<Value>>,
    pub dotnet_rules: Vec<Value>,
}

fn impact_rules(document: Value) -> CoreResult<Vec<Value>> {
    let mut filtered = Vec::new();
    for rule in document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        if is_component_impact_rule(&rule)? {
            filtered.push(rule);
        }
    }
    Ok(filtered)
}

pub fn load_image_rules() -> CoreResult<ImageRules> {
    let container = load_data_file("registry/container.json")?;
    let dotnet = load_data_file("registry/dotnet.json")?;
    let all = impact_rules(container)?;
    let mut registries: HashMap<&str, Vec<Value>> = HashMap::new();
    for (_, config) in runtime_images() {
        if !registries.contains_key(config.file) {
            registries.insert(config.file, impact_rules(load_data_file(config.file)?)?);
        }
    }
    let mut rules = rules_by_repository(&all);
    let mut runtime_rules = Vec::new();
    for (repository, config) in runtime_images() {
        let registry_rules = registries.get(config.file).cloned().unwrap_or_default();
        let matching: Vec<Value> = registry_rules
            .into_iter()
            .filter(|rule| {
                let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
                let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
                config
                    .rules
                    .iter()
                    .any(|(source_purl, prefix)| purl == *source_purl && id.starts_with(prefix))
            })
            .collect();
        if matching.is_empty() {
            continue;
        }
        rules.insert(repository.to_owned(), matching.clone());
        runtime_rules.extend(matching);
    }
    let mut combined = all;
    combined.extend(runtime_rules);
    let dotnet_rules = impact_rules(dotnet)?
        .into_iter()
        .filter(|rule| {
            rule.get("purl").and_then(Value::as_str) == Some("pkg:generic/dotnet")
                && rule
                    .get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| id.starts_with("dotnet.runtime."))
        })
        .collect();
    Ok(ImageRules {
        all: combined,
        rules,
        dotnet_rules,
    })
}

pub fn rules_for(image: &ImageReference, rules: &ImageRules) -> Option<Vec<Value>> {
    if image.registry == "docker.io" {
        return rules.rules.get(&image.repository).cloned();
    }
    if image.registry == MICROSOFT_REGISTRY && DOTNET_IMAGES.contains(&image.repository.as_str()) {
        return Some(rules.dotnet_rules.clone());
    }
    None
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageLifecycleResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<Vec<MatchedRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MatchedRule {
    pub rule: Value,
    pub version: String,
}

pub fn lifecycle_matches(result: &ImageLifecycleResult) -> Vec<MatchedRule> {
    let mut matches = Vec::new();
    if let (Some(rule), Some(version)) = (&result.rule, &result.version) {
        matches.push(MatchedRule {
            rule: rule.clone(),
            version: version.clone(),
        });
    }
    if let Some(extra) = &result.extra {
        matches.extend(extra.clone());
    }
    matches
}

fn rule_field<'a>(rule: &'a Value, key: &str) -> &'a str {
    rule.get(key).and_then(Value::as_str).unwrap_or("")
}

fn error_text(error: JsError) -> String {
    error.message
}

pub fn image_lifecycle(
    image: &ImageReference,
    rules: &ImageRules,
) -> CoreResult<ImageLifecycleResult> {
    let Some(candidates) = rules_for(image, rules) else {
        return Ok(ImageLifecycleResult {
            rule: None,
            version: None,
            extra: None,
            reason: None,
        });
    };
    let resolved_tag = if image.registry == "docker.io" && image.tag.is_some() {
        Some(resolve_codename(
            &image.repository,
            image.tag.as_deref().unwrap_or(""),
        ))
    } else {
        image.tag.clone()
    };
    let runtime_classified = resolved_tag.as_deref().map(|tag| runtime_tag(image, tag));
    let class = classify_tag(
        runtime_classified.as_deref(),
        image.digest.as_deref(),
        tag_variant(image),
        image.tag.as_deref(),
    );
    let (lowest, highest, version) = match class {
        TagClass::Unclassified { reason } => {
            return Ok(ImageLifecycleResult {
                rule: None,
                version: None,
                extra: None,
                reason: Some(reason),
            });
        }
        TagClass::Versions {
            lowest,
            highest,
            version,
        } => (lowest, highest, version),
    };
    let mut extra = Vec::new();
    let otp = if image.registry == "docker.io"
        && image.repository == "library/elixir"
        && let Some(tag) = resolved_tag.as_deref()
    {
        otp_bounds(tag)
    } else {
        None
    };
    if let Some(otp) = otp
        && let Some(rule) = candidates.iter().find(|item| {
            rule_field(item, "id").starts_with("elixir.erlang.")
                && rule_covers(item, &otp.lowest).unwrap_or(false)
                && rule_covers(item, &otp.highest).unwrap_or(false)
        })
    {
        extra.push(MatchedRule {
            rule: rule.clone(),
            version: otp.version,
        });
    }
    let extra_field = if extra.is_empty() { None } else { Some(extra) };
    if let Some(rule) = candidates.iter().find(|item| {
        rule_covers(item, &lowest).unwrap_or(false) && rule_covers(item, &highest).unwrap_or(false)
    }) {
        return Ok(ImageLifecycleResult {
            rule: Some(rule.clone()),
            version: Some(version),
            extra: extra_field,
            reason: None,
        });
    }
    let leaks = candidates
        .iter()
        .any(|item| rule_overlaps(item, &format!(">={lowest} <={highest}")).unwrap_or(false));
    if leaks {
        let _ = error_text(JsError::error(""));
        return Ok(ImageLifecycleResult {
            rule: None,
            version: None,
            extra: extra_field,
            reason: Some(format!(
                "the tag \"{}\" is a floating release line that spans supported and unsupported versions",
                image.tag.as_deref().unwrap_or("")
            )),
        });
    }
    Ok(ImageLifecycleResult {
        rule: None,
        version: None,
        extra: extra_field,
        reason: None,
    })
}

pub fn is_official_application_image(image: &ImageReference) -> bool {
    image.registry == "docker.io"
        && image.repository.starts_with("library/")
        && !matches!(
            image.repository.as_str(),
            "library/debian" | "library/ubuntu" | "library/alpine"
        )
}

pub fn lifecycle_result_json(result: &ImageLifecycleResult) -> Value {
    serde_json::to_value(result).unwrap_or_else(|_| json!({}))
}

#[allow(dead_code)]
fn _map_helper() -> Map<String, Value> {
    Map::new()
}

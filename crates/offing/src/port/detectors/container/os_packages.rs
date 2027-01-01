//! Port of `src/detectors/container/os-packages.ts`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::port::detectors::container::image_lifecycle::{ImageReference, image_reference};
use crate::port::detectors::container::package_claims::{
    ClaimVerdict, PackageFacts, package_claim_verdict_with_support,
};
use crate::port::detectors::container::package_database::{
    InstalledPackage, RootfsPackageDatabase,
};
use crate::port::detectors::container::parse_dockerfile::{
    DockerfileStage, LogicalLine, line_at, logical_lines, parse_dockerfile_build,
};
use crate::port::detectors::container::rootfs::RootfsOsRelease;
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paid_support::with_paid_support;
use crate::port::required::{CoreResult, js_trim};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{DetectorFinding, DetectorUnclassifiedReference, SourceLocation};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Distribution {
    Debian,
    Ubuntu,
    Alpine,
    Redhat,
}

impl Distribution {
    pub fn as_str(self) -> &'static str {
        match self {
            Distribution::Debian => "debian",
            Distribution::Ubuntu => "ubuntu",
            Distribution::Alpine => "alpine",
            Distribution::Redhat => "redhat",
        }
    }

    pub fn purl_type(self) -> &'static str {
        match self {
            Distribution::Debian | Distribution::Ubuntu => "deb",
            Distribution::Alpine => "apk",
            Distribution::Redhat => "rpm",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manager {
    Apt,
    Apk,
    Yum,
}

impl Manager {
    fn purl_type(self) -> &'static str {
        match self {
            Manager::Apt => "deb",
            Manager::Apk => "apk",
            Manager::Yum => "rpm",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallLine {
    pub manager: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub offset: usize,
}

static COMMAND_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&&|\|\||[;|]|\d*>>?(?:&\d)?|[^\s;|&<>]+|[&<]").unwrap());
static PACKAGE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9+._-]*$").unwrap());
static YUM_VERSIONED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(.+?)-(\d[^-]*-[^-]*\.el\d[^-]*?)(?:\.(?:x86_64|aarch64|noarch))?$").unwrap()
});
static DEB_PACKAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^=~<>/]+)(?:(=)([^=~<>]+)|[~<>/].*)?$").unwrap());
static RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)^RUN\s+(?:--\S+\s+)*([\s\S]+)$").unwrap());
static UBI_REPOSITORY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:redhat/)?ubi\d+(?:[-/]|$)").unwrap());
static UBI_REGISTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:docker\.io|registry(?:\.access)?\.redhat\.(?:com|io))$").unwrap()
});
static ALPINE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|-)alpine(?:\d|-|$)").unwrap());
static DEBIAN_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|-)(?:buster|bullseye|bookworm|trixie)(?:-|$)").unwrap());
static UBUNTU_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\d+").unwrap());
static ALPINE_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\d+").unwrap());
static REDHAT_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+").unwrap());
static UBI_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"ubi(\d+)").unwrap());
static ALPINE_TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"alpine(\d+\.\d+)").unwrap());
static DEBIAN_TAG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|-)(buster|bullseye|bookworm|trixie)(?:-|$)").unwrap());
static ASSIGNMENT_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_]\w*=").unwrap());

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}
fn utf16_index(text: &str, byte_index: usize) -> usize {
    text[..byte_index.min(text.len())].encode_utf16().count()
}

fn command_words(script: &str, base: usize) -> Vec<Vec<Word>> {
    let mut result: Vec<Vec<Word>> = vec![Vec::new()];
    for matched in COMMAND_TOKEN.find_iter(script) {
        let text = matched.as_str();
        let offset = base + utf16_index(script, matched.start());
        let redirect = text.starts_with('<')
            || text
                .find('>')
                .is_some_and(|index| text[..index].chars().all(|c| c.is_ascii_digit()));
        if matches!(text, "&&" | "||" | ";" | "|" | "&") || redirect {
            result.push(Vec::new());
        } else {
            let decoded = if text.len() >= 2
                && matches!(text.as_bytes()[0], b'"' | b'\'')
                && text.as_bytes()[text.len() - 1] == text.as_bytes()[0]
            {
                text[1..text.len() - 1].to_owned()
            } else {
                text.to_owned()
            };
            if let Some(last) = result.last_mut() {
                last.push(Word {
                    text: decoded,
                    offset,
                });
            }
        }
    }
    result
}

fn package_of(manager: Manager, word: &str) -> Option<(String, Option<String>)> {
    if manager == Manager::Yum {
        if let Some(captures) = YUM_VERSIONED.captures(word)
            && let (Some(name), Some(version)) = (captures.get(1), captures.get(2))
        {
            return Some((name.as_str().to_owned(), Some(version.as_str().to_owned())));
        }
        return PACKAGE_NAME.is_match(word).then(|| (word.to_owned(), None));
    }
    let captures = DEB_PACKAGE.captures(word)?;
    let name = captures.get(1)?.as_str();
    if !PACKAGE_NAME.is_match(name) {
        return None;
    }
    let version = match (captures.get(2), captures.get(3)) {
        (Some(_), Some(version)) if !version.as_str().contains(['$', '*']) => {
            Some(version.as_str().to_owned())
        }
        _ => None,
    };
    Some((name.to_owned(), version))
}

fn command_installs(words: &[Word], logical: &LogicalLine) -> Vec<InstallLine> {
    let prefixes = ["sudo", "then", "do", "else", "!", "{", "("];
    let Some(start) = words.iter().position(|word| {
        !prefixes.contains(&word.text.as_str()) && !ASSIGNMENT_PREFIX.is_match(&word.text)
    }) else {
        return Vec::new();
    };
    let (manager, verb) = match words[start].text.as_str() {
        "apt-get" | "apt" => (Manager::Apt, "install"),
        "apk" => (Manager::Apk, "add"),
        "yum" => (Manager::Yum, "install"),
        _ => return Vec::new(),
    };
    let mut found = Vec::new();
    let mut installing = false;
    let mut index = start + 1;
    while index < words.len() {
        let word = &words[index];
        if word.text.starts_with('-') {
            let takes_value = match manager {
                Manager::Apt => {
                    matches!(
                        word.text.as_str(),
                        "-t" | "-o" | "-c" | "--target-release" | "--option"
                    )
                }
                Manager::Apk => matches!(
                    word.text.as_str(),
                    "-t" | "-X" | "-p" | "--virtual" | "--repository" | "--root"
                ),
                Manager::Yum => matches!(
                    word.text.as_str(),
                    "-c" | "-x"
                        | "--installroot"
                        | "--releasever"
                        | "--enablerepo"
                        | "--disablerepo"
                        | "--exclude"
                ),
            };
            if takes_value {
                index += 1;
            }
        } else if !installing {
            if word.text != verb {
                break;
            }
            installing = true;
        } else if let Some((name, version)) = package_of(manager, &word.text) {
            found.push(InstallLine {
                manager: manager.as_str().to_owned(),
                name,
                version,
                line: line_at(logical, word.offset),
            });
        }
        index += 1;
    }
    found
}

impl Manager {
    fn as_str(self) -> &'static str {
        match self {
            Manager::Apt => "apt",
            Manager::Apk => "apk",
            Manager::Yum => "yum",
        }
    }
}

fn run_installs(logical: &LogicalLine) -> Vec<InstallLine> {
    let Some(captures) = RUN.captures(&logical.text) else {
        return Vec::new();
    };
    let Some(script) = captures.get(1) else {
        return Vec::new();
    };
    if script.as_str().starts_with('[') {
        return Vec::new();
    }
    let base = utf16_len(&logical.text) - utf16_len(script.as_str());
    command_words(script.as_str(), base)
        .iter()
        .flat_map(|words| command_installs(words, logical))
        .collect()
}

/// The distribution an image reference states.
pub fn image_distribution(image: &ImageReference) -> Option<Distribution> {
    let repository = &image.repository;
    if UBI_REPOSITORY.is_match(repository) && UBI_REGISTRY.is_match(&image.registry) {
        return Some(Distribution::Redhat);
    }
    if image.registry != "docker.io" || !repository.starts_with("library/") {
        return None;
    }
    let name = &repository["library/".len()..];
    if matches!(name, "debian" | "ubuntu" | "alpine") {
        return Some(match name {
            "debian" => Distribution::Debian,
            "ubuntu" => Distribution::Ubuntu,
            _ => Distribution::Alpine,
        });
    }
    let tag = image.tag.as_deref().unwrap_or("");
    if ALPINE_TAG.is_match(tag) {
        return Some(Distribution::Alpine);
    }
    if DEBIAN_TAG.is_match(tag) {
        return Some(Distribution::Debian);
    }
    None
}

fn stage_image(stages: &[DockerfileStage], line: usize) -> Option<ImageReference> {
    let mut index = stages.iter().rposition(|stage| stage.line < line)?;
    while let Some(parent) = stages[index].parent {
        index = parent;
    }
    image_reference(&stages[index].resolved)
}

fn claim_release(distribution: Distribution, value: &str) -> Option<String> {
    match distribution {
        Distribution::Debian => {
            let major = value.split('.').next().unwrap_or("");
            if let Some(row) = velella_ebb::image_variants::codename("debian", value)
                && let Some(codename) = row.get("codename").and_then(Value::as_str)
            {
                return Some(codename.to_owned());
            }
            velella_ebb::image_variants::codenames_of("debian")
                .into_iter()
                .find(|row| row.get("version").and_then(Value::as_str) == Some(major))
                .and_then(|row| row.get("codename").and_then(Value::as_str))
                .map(str::to_owned)
        }
        Distribution::Ubuntu => {
            if let Some(matched) = UBUNTU_VERSION.find(value) {
                return Some(matched.as_str().to_owned());
            }
            velella_ebb::image_variants::codename("ubuntu", value)
                .and_then(|row| row.get("version").and_then(Value::as_str))
                .map(str::to_owned)
        }
        Distribution::Alpine => ALPINE_VERSION.find(value).map(|m| m.as_str().to_owned()),
        Distribution::Redhat => REDHAT_VERSION.find(value).map(|m| m.as_str().to_owned()),
    }
}

fn image_release(image: &ImageReference, distribution: Distribution) -> Option<String> {
    let tag = image.tag.as_deref().unwrap_or("");
    if distribution == Distribution::Redhat {
        return UBI_NUMBER
            .captures(&image.repository)
            .and_then(|captures| captures.get(1))
            .map(|m| m.as_str().to_owned());
    }
    let value = if image.repository == format!("library/{}", distribution.as_str()) {
        tag.split('-').next().map(str::to_owned)
    } else if distribution == Distribution::Alpine {
        ALPINE_TAG_VERSION
            .captures(tag)
            .and_then(|captures| captures.get(1))
            .map(|m| m.as_str().to_owned())
    } else {
        DEBIAN_TAG_VERSION
            .captures(tag)
            .and_then(|captures| captures.get(1))
            .map(|m| m.as_str().to_owned())
    };
    value.and_then(|value| claim_release(distribution, &value))
}

pub fn package_purl(distribution: Distribution, name: &str) -> String {
    format!(
        "pkg:{}/{}/{}",
        distribution.purl_type(),
        distribution.as_str(),
        name.to_lowercase()
    )
}

fn group_by<T>(items: &[T], key: impl Fn(&T) -> String) -> IndexMap<String, Vec<T>>
where
    T: Clone,
{
    let mut groups: IndexMap<String, Vec<T>> = IndexMap::new();
    for item in items {
        groups.entry(key(item)).or_default().push(item.clone());
    }
    groups
}

#[derive(Clone, Debug, Default)]
pub struct DistributionData {
    pub rules: IndexMap<String, Vec<Value>>,
    pub claims: IndexMap<String, Vec<Value>>,
}

pub fn load_distribution_data() -> CoreResult<DistributionData> {
    let registry = load_data_file("registry/distro.json")?;
    let mut rules = Vec::new();
    for rule in registry
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        if is_component_impact_rule(&rule)? {
            rules.push(rule);
        }
    }
    let claims = registry
        .pointer("/supportContext/claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(DistributionData {
        rules: group_by(&rules, |rule| {
            rule.get("purl")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        }),
        claims: group_by(&claims, |claim| {
            claim
                .get("purl")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        }),
    })
}

fn claim_verdict(
    data: &DistributionData,
    distribution: Distribution,
    facts: &PackageFacts,
    name: &str,
) -> CoreResult<(ClaimVerdict, Option<Value>)> {
    let purl = package_purl(distribution, name);
    let claims = data.claims.get(&purl).cloned().unwrap_or_default();
    package_claim_verdict_with_support(&claims, facts)
}

pub fn distribution_rule(
    rules: &IndexMap<String, Vec<Value>>,
    distribution: Distribution,
    name: &str,
    version: &str,
) -> Option<Value> {
    let purl = package_purl(distribution, name);
    rules
        .get(&purl)?
        .iter()
        .find(|rule| rule_covers(rule, version).unwrap_or(false))
        .cloned()
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PackageResults {
    pub findings: Vec<DetectorFinding>,
    pub unclassified: Vec<DetectorUnclassifiedReference>,
}

fn finding_with_claim(
    claimed: Value,
    id: String,
    summary: String,
    path: &str,
    line: Option<usize>,
    support: Option<Value>,
) -> DetectorFinding {
    let mut map = match claimed {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    map.insert("id".into(), Value::String(id));
    map.insert("summary".into(), Value::String(summary));
    let mut location = Map::new();
    location.insert("path".into(), Value::String(path.to_owned()));
    if let Some(line) = line {
        location.insert("line".into(), Value::from(line as u64));
    }
    map.insert("location".into(), Value::Object(location));
    let value = Value::Object(map);
    if let Some(support) = support {
        let _ = with_paid_support(&value, &support);
    }
    serde_json::from_value(value).unwrap_or_else(|_| DetectorFinding {
        id: String::new(),
        rule_id: String::new(),
        title: String::new(),
        summary: String::new(),
        severity: crate::types::Severity::Info,
        confidence: None,
        location: SourceLocation {
            path: path.to_owned(),
            line: line.map(|value| value as f64),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: None,
        requires: None,
        deadline: None,
        support: None,
        sources: Vec::new(),
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: None,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn judge_install(
    install: &InstallLine,
    image: Option<&ImageReference>,
    path: &str,
    data: &DistributionData,
    results: &mut PackageResults,
) -> CoreResult<()> {
    let manager = match install.manager.as_str() {
        "apt" => Manager::Apt,
        "apk" => Manager::Apk,
        _ => Manager::Yum,
    };
    let stated = image.and_then(image_distribution);
    let distribution =
        stated.filter(|distribution| distribution.purl_type() == manager.purl_type());
    if let Some(distribution) = distribution
        && let Some(version) = &install.version
    {
        let release = image.and_then(|image| image_release(image, distribution));
        let mut claimed = None;
        let mut support = None;
        if let Some(release) = release {
            let facts = PackageFacts {
                purl: package_purl(distribution, &install.name),
                version: version.clone(),
                distribution: distribution.as_str().to_owned(),
                release,
                architecture: None,
                stream: None,
            };
            let (verdict, found_support) =
                claim_verdict(data, distribution, &facts, &install.name)?;
            support = found_support;
            claimed = Some(verdict);
        }
        match claimed {
            Some(ClaimVerdict::Supported) => return Ok(()),
            Some(ClaimVerdict::Finding(value)) => {
                let claimed_summary = value
                    .get("summary")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let rule_id = value
                    .get("ruleId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let summary = format!(
                    "{path} installs {} {version}. {claimed_summary}",
                    install.name
                );
                results.findings.push(finding_with_claim(
                    value,
                    format!("{rule_id}:{path}:{}", install.line),
                    summary,
                    path,
                    Some(install.line),
                    support,
                ));
                return Ok(());
            }
            _ => {}
        }
        if let Some(rule) = distribution_rule(&data.rules, distribution, &install.name, version) {
            let summary = format!(
                "{path} installs {} {version}. {}",
                install.name,
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            results
                .findings
                .push(rule_finding(&rule, path, install.line as f64, &summary)?);
            return Ok(());
        }
    }
    let reason = match (distribution, &install.version) {
        (None, _) => "the base image does not state a supported distribution",
        (Some(_), None) => "the install line does not pin a version",
        (Some(distribution), Some(_)) => {
            return {
                results.unclassified.push(DetectorUnclassifiedReference {
                    component: install.name.clone(),
                    reference: format!(
                        "{}={}",
                        install.name,
                        install.version.as_deref().unwrap_or("")
                    ),
                    reason: format!(
                        "no-data: Ebb has no lifecycle rule for this {} version",
                        distribution.as_str()
                    ),
                    location: SourceLocation {
                        path: path.to_owned(),
                        line: Some(install.line as f64),
                        column: None,
                        json_pointer: None,
                    },
                });
                Ok(())
            };
        }
    };
    results.unclassified.push(DetectorUnclassifiedReference {
        component: install.name.clone(),
        reference: match &install.version {
            Some(version) => format!("{}={version}", install.name),
            None => install.name.clone(),
        },
        reason: format!("no-data: {reason}"),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(install.line as f64),
            column: None,
            json_pointer: None,
        },
    });
    Ok(())
}

/// Judge every package a Dockerfile installs, at the line that names it.
pub fn judge_dockerfile_packages(
    contents: &str,
    path: &str,
    data: &DistributionData,
) -> CoreResult<PackageResults> {
    let mut results = PackageResults::default();
    let build = parse_dockerfile_build(contents, true);
    if build.stages.is_empty() {
        return Ok(results);
    }
    for logical in logical_lines(contents) {
        for install in run_installs(&logical) {
            let image = stage_image(&build.stages, install.line);
            judge_install(&install, image.as_ref(), path, data, &mut results)?;
        }
    }
    Ok(results)
}

const MAXIMUM_NAMED: usize = 10;

fn unknown_installed(path: &str, names: &[String], total: usize) -> DetectorUnclassifiedReference {
    let rest = names.len().saturating_sub(MAXIMUM_NAMED);
    let shown = names
        .iter()
        .take(MAXIMUM_NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    DetectorUnclassifiedReference {
        component: "os-packages".to_owned(),
        reference: format!("{} of {total} installed packages", names.len()),
        reason: format!(
            "no-data: Ebb has no lifecycle rule for {shown}{}",
            if rest > 0 {
                format!(" and {rest} more")
            } else {
                String::new()
            }
        ),
        location: SourceLocation {
            path: path.to_owned(),
            line: None,
            column: None,
            json_pointer: None,
        },
    }
}

fn installed_finding(rule: &Value, item: &InstalledPackage) -> CoreResult<DetectorFinding> {
    let summary = format!(
        "{} has {} {} installed. {}",
        item.path,
        item.name,
        item.version,
        rule.get("summary").and_then(Value::as_str).unwrap_or("")
    );
    let mut finding = rule_finding(rule, &item.path, item.line.unwrap_or(1) as f64, &summary)?;
    if item.line.is_none() {
        let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        finding.id = format!("{rule_id}:{}:{}", item.path, item.name);
        finding.location = SourceLocation {
            path: item.path.clone(),
            line: None,
            column: None,
            json_pointer: None,
        };
    }
    Ok(finding)
}

fn installed_claim(
    claimed: Value,
    item: &InstalledPackage,
    support: Option<Value>,
) -> CoreResult<DetectorFinding> {
    let rule_id = claimed
        .get("ruleId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let claimed_summary = claimed
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let line_name = item
        .line
        .map(|line| line.to_string())
        .unwrap_or_else(|| item.name.clone());
    Ok(finding_with_claim(
        claimed,
        format!("{rule_id}:{}:{line_name}", item.path),
        format!(
            "{} has {} {} installed. {claimed_summary}",
            item.path, item.name, item.version
        ),
        &item.path,
        item.line,
        support,
    ))
}

struct InstalledSystem {
    distribution: Distribution,
    release: Option<String>,
}

fn installed_system(os_release: Option<&RootfsOsRelease>) -> Option<InstalledSystem> {
    let id = os_release.map(|release| release.id.as_str()).unwrap_or("");
    let distribution = match id {
        "debian" => Distribution::Debian,
        "ubuntu" => Distribution::Ubuntu,
        "alpine" => Distribution::Alpine,
        "rhel" => Distribution::Redhat,
        _ => return None,
    };
    let version_id = os_release.and_then(|release| release.version_id.as_deref());
    let codename = os_release.and_then(|release| release.codename.as_deref());
    let stated = if distribution == Distribution::Debian {
        codename.or(version_id)
    } else {
        version_id.or(codename)
    };
    Some(InstalledSystem {
        distribution,
        release: stated.and_then(|value| claim_release(distribution, value)),
    })
}

enum InstalledJudgement {
    Undefined,
    Supported,
    Finding(Box<DetectorFinding>),
}

fn judge_installed(
    item: &InstalledPackage,
    system: Option<&InstalledSystem>,
    data: &DistributionData,
) -> CoreResult<InstalledJudgement> {
    let Some(system) = system else {
        return Ok(InstalledJudgement::Undefined);
    };
    if let Some(release) = &system.release {
        let facts = PackageFacts {
            purl: package_purl(system.distribution, &item.name),
            version: item.version.clone(),
            distribution: system.distribution.as_str().to_owned(),
            release: release.clone(),
            architecture: item.arch.clone(),
            stream: item.stream.clone(),
        };
        let (verdict, support) = claim_verdict(data, system.distribution, &facts, &item.name)?;
        match verdict {
            ClaimVerdict::Supported => return Ok(InstalledJudgement::Supported),
            ClaimVerdict::Finding(value) => {
                return Ok(InstalledJudgement::Finding(Box::new(installed_claim(
                    value, item, support,
                )?)));
            }
            ClaimVerdict::Undefined => {}
        }
    }
    if let Some(rule) =
        distribution_rule(&data.rules, system.distribution, &item.name, &item.version)
    {
        return Ok(InstalledJudgement::Finding(Box::new(installed_finding(
            &rule, item,
        )?)));
    }
    Ok(InstalledJudgement::Undefined)
}

/// Judge the packages a root filesystem's database lists, against its `os-release`.
pub fn judge_installed_packages(
    database: &RootfsPackageDatabase,
    os_release: Option<&RootfsOsRelease>,
    data: &DistributionData,
) -> CoreResult<PackageResults> {
    let system = installed_system(os_release);
    let mut results = PackageResults::default();
    for (path, items) in group_by(&database.installed, |item| item.path.clone()) {
        let mut unknown = Vec::new();
        for item in &items {
            match judge_installed(item, system.as_ref(), data)? {
                InstalledJudgement::Finding(finding) => results.findings.push(*finding),
                InstalledJudgement::Undefined => unknown.push(item.name.clone()),
                InstalledJudgement::Supported => {}
            }
        }
        if !unknown.is_empty() {
            results
                .unclassified
                .push(unknown_installed(&path, &unknown, items.len()));
        }
    }
    for path in &database.unread {
        results.unclassified.push(DetectorUnclassifiedReference {
            component: "os-packages".to_owned(),
            reference: "package database".to_owned(),
            reason: "no-data: the package database could not be read".to_owned(),
            location: SourceLocation {
                path: path.clone(),
                line: None,
                column: None,
                json_pointer: None,
            },
        });
    }
    Ok(results)
}

#[allow(dead_code)]
fn _trim_helper(value: &str) -> &str {
    js_trim(value)
}

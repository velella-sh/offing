//! Rule matching helpers for the Terraform detector.

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

use crate::port::required::js_trim;
use crate::port::verdict::rule_covers;
use velella_ebb::purl::purl_identity;
use velella_ebb::vers::parse_vers_lenient;

pub const TERRAFORM_PURL: &str = "pkg:generic/terraform";
pub const REGISTRY_HOST: &str = "registry.terraform.io";
const OPEN_END: &str = "999999999";

static EXACT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^=?\s*(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$").expect("exact version regex")
});
static PESSIMISTIC_PATCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^~>\s*(\d+)\.(\d+)\.(\d+)$").expect("pessimistic version regex"));
pub static PARTIAL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:-[0-9A-Za-z][0-9A-Za-z._-]*)?$")
        .expect("partial version regex")
});
static PROVIDER_PART: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*$").expect("provider part regex"));

/// The Package URL of a provider on the public registry.
pub fn provider_purl(namespace: &str, name: &str) -> String {
    format!("pkg:generic/terraform-provider/{namespace}/{name}")
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProviderSource {
    pub namespace: String,
    pub name: String,
}

/// `namespace` and `name` of a `required_providers` source, or undefined for a non-default registry host.
pub fn provider_source(source: Option<&str>, local_name: &str) -> Option<ProviderSource> {
    let fallback = format!("hashicorp/{local_name}");
    let raw = source.unwrap_or(&fallback);
    let mut parts: Vec<&str> = raw.split('/').collect();
    if parts.len() == 3 {
        if parts[0].to_lowercase() != REGISTRY_HOST {
            return None;
        }
        parts.remove(0);
    }
    if parts.len() != 2 || !parts.iter().all(|part| PROVIDER_PART.is_match(part)) {
        return None;
    }
    Some(ProviderSource {
        namespace: parts[0].to_lowercase(),
        name: parts[1].to_lowercase(),
    })
}

pub fn rules_by_purl(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut grouped: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(key) = purl_identity(purl) else {
            continue;
        };
        grouped.entry(key).or_default().push(rule.clone());
    }
    grouped
}

pub fn contains_all(rule: &Value, versions: &[String]) -> bool {
    versions
        .iter()
        .all(|version| rule_covers(rule, version).unwrap_or(false))
}

pub fn first_matching_rule(rules: &[Value], versions: &[String]) -> Option<Value> {
    rules
        .iter()
        .find(|rule| contains_all(rule, versions))
        .cloned()
}

pub fn covers_every_version(rule: &Value) -> bool {
    rule.get("vers")
        .and_then(Value::as_str)
        .and_then(|vers| parse_vers_lenient(vers).ok())
        .is_some_and(|range| range.all)
}

/// The rule a declared version or constraint matches.
pub fn rule_for_declared(rules: &[Value], value: &str) -> Option<Value> {
    let trimmed = js_trim(value);
    if let Some(captures) = EXACT_VERSION.captures(trimmed)
        && let Some(exact) = captures.get(1)
    {
        return first_matching_rule(rules, &[exact.as_str().to_owned()]);
    }
    if let Some(captures) = PESSIMISTIC_PATCH.captures(trimmed) {
        let major = captures.get(1).map(|group| group.as_str()).unwrap_or("");
        let minor = captures.get(2).map(|group| group.as_str()).unwrap_or("");
        let patch = captures.get(3).map(|group| group.as_str()).unwrap_or("");
        let low = format!("{major}.{minor}.{patch}");
        let high = format!("{major}.{minor}.{OPEN_END}");
        if let Some(rule) = first_matching_rule(rules, &[low, high]) {
            return Some(rule);
        }
    }
    rules
        .iter()
        .find(|rule| covers_every_version(rule))
        .cloned()
}

/// The first rule whose VERS range contains every release a partial version could mean.
pub fn rule_for_partial_version(rules: &[Value], value: &str) -> Option<Value> {
    let captures = PARTIAL_VERSION.captures(js_trim(value))?;
    let major = captures.get(1).map(|group| group.as_str()).unwrap_or("");
    let minor = captures.get(2).map(|group| group.as_str());
    let patch = captures.get(3).map(|group| group.as_str());
    let low = format!("{major}.{}.{}", minor.unwrap_or("0"), patch.unwrap_or("0"));
    let high = format!(
        "{major}.{}.{}",
        minor.unwrap_or(OPEN_END),
        patch.unwrap_or(OPEN_END)
    );
    let versions = if low == high {
        vec![low]
    } else {
        vec![low, high]
    };
    rules
        .iter()
        .find(|rule| contains_all(rule, &versions))
        .cloned()
}

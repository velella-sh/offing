//! Port of `src/detectors/kubernetes/helm-charts.ts`.

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

const PREFIX: &str = "pkg:generic/helm-chart/";

fn repository_address_inner(repository: &str) -> Option<String> {
    let text = crate::port::required::js_trim(repository);
    let colon = text.find(':')?;
    let scheme = text[..colon].to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let rest = text.get(colon + 1..)?;
    let rest = rest.strip_prefix("//")?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    if host_port.is_empty() {
        return None;
    }
    let mut host = host_port.to_ascii_lowercase();
    if scheme == "http" && host.ends_with(":80") {
        host.truncate(host.len() - 3);
    } else if scheme == "https" && host.ends_with(":443") {
        host.truncate(host.len() - 4);
    }
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    let tail = &rest[authority_end..];
    let path_end = tail.find(['?', '#']).unwrap_or(tail.len());
    let path = &tail[..path_end];
    let path = normalize_url_path(path);
    let address = format!("{host}{path}");
    let address = address.trim_end_matches('/').to_ascii_lowercase();
    Some(address)
}

fn percent_encode_path_segment(segment: &str) -> String {
    let mut out = String::new();
    for character in segment.chars() {
        if character.is_ascii()
            && !character.is_ascii_control()
            && character != ' '
            && !matches!(character, '"' | '<' | '>' | '`' | '{' | '}')
        {
            out.push(character);
        } else {
            let mut bytes = [0u8; 4];
            for byte in character.encode_utf8(&mut bytes).as_bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

fn is_dot_segment(segment: &str) -> bool {
    segment.eq_ignore_ascii_case("%2e") || segment == "."
}

fn is_dot_dot_segment(segment: &str) -> bool {
    let lower = segment.to_ascii_lowercase();
    matches!(lower.as_str(), ".." | "%2e." | ".%2e" | "%2e%2e")
}

fn normalize_url_path(path: &str) -> String {
    if path.is_empty() {
        return "/".to_owned();
    }
    let mut segments: Vec<String> = Vec::new();
    for segment in path.trim_start_matches('/').split('/') {
        if is_dot_segment(segment) {
            continue;
        }
        if is_dot_dot_segment(segment) {
            segments.pop();
            continue;
        }
        segments.push(percent_encode_path_segment(segment));
    }
    format!("/{}", segments.join("/"))
}

/// Host and path of an HTTP repository URL, lower case and without a trailing slash.
pub fn repository_address(repository: &str) -> Option<String> {
    repository_address_inner(repository)
}

/// Publisher name by repository address.
pub fn chart_publishers(rules: &[Value]) -> IndexMap<String, String> {
    let mut publishers = IndexMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Some(publisher) = purl
            .strip_prefix(PREFIX)
            .and_then(|rest| rest.split('/').next())
            .filter(|publisher| !publisher.is_empty())
        else {
            continue;
        };
        let Some(sources) = rule.get("sources").and_then(Value::as_array) else {
            continue;
        };
        for source in sources {
            let Some(url) = source.get("url").and_then(Value::as_str) else {
                continue;
            };
            let Some(base) = url.strip_suffix("/index.yaml") else {
                continue;
            };
            if let Some(address) = repository_address(base) {
                publishers.insert(address, publisher.to_owned());
            }
        }
    }
    publishers
}

pub fn chart_purl(
    repository: &str,
    name: &str,
    publishers: &IndexMap<String, String>,
) -> Option<String> {
    let address = repository_address(repository)?;
    let moved = match address.as_str() {
        "charts.bitnami.com/bitnami" => "repo.broadcom.com/bitnami-files",
        "stevehipwell.github.io/helm-charts" => "steve.hipwell.xyz/helm-charts",
        other => other,
    };
    let publisher = publishers.get(moved)?;
    Some(format!("{PREFIX}{publisher}/{name}"))
}

static CHART_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v?([0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?)(?:\+[0-9A-Za-z.-]+)?$")
        .expect("chart version regex")
});

/// The semantic version of a literal pin, or undefined for a range or no version.
pub fn chart_version(version: Option<&str>) -> Option<String> {
    let value = version.unwrap_or("");
    CHART_VERSION
        .captures(value)
        .and_then(|captures| captures.get(1).map(|group| group.as_str().to_owned()))
}

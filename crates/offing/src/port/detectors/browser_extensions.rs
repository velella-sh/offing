//! Port of `src/detectors/browser-extensions.ts`.

use crate::port::detectors::browser_extensions::parse::parse_browser_extensions;
use crate::port::detectors::read_optional::read_optional;
use crate::port::ebb_data::load_data_file;
use crate::port::required::CoreResult;
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::source_files::source_files;
use crate::port::verdict::rule_covers;
use crate::types::{DetectorContext, DetectorFinding};
use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::LazyLock;

const PURL_PREFIX: &str = "pkg:generic/browser-extension/";
const MIGRATION_GUIDE: &str = "https://developer.chrome.com/docs/extensions/develop/migrate";
static FIXTURE_DIRECTORY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)(?:fixtures|__fixtures__|testdata|vendor)/").expect("fixture dir")
});

pub mod parse;

pub fn target(rule: &Value) -> (String, String) {
    let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
    let rest = purl.strip_prefix(PURL_PREFIX).unwrap_or(purl);
    let mut parts = rest.split('/');
    let browser = parts.next().unwrap_or("");
    let target = parts.collect::<Vec<_>>().join("/");
    (browser.to_owned(), target)
}

pub fn manifest_findings(
    rules: &[Value],
    path: &str,
    manifest: &Value,
) -> CoreResult<Vec<DetectorFinding>> {
    let version = manifest
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut applicable = Vec::new();
    for rule in rules {
        let has_vers = rule.get("vers").is_some_and(|vers| match vers {
            Value::Null => false,
            Value::String(text) => !text.is_empty(),
            _ => true,
        });
        if has_vers && rule_covers(rule, version)? {
            applicable.push(rule.clone());
        }
    }
    let mut findings = Vec::new();
    let line = manifest.get("line").and_then(Value::as_f64).unwrap_or(0.0);
    let gecko = manifest
        .get("gecko")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    for rule in &applicable {
        if target(rule).1 == "manifest" {
            let firefox = if gecko {
                " Firefox still runs Manifest V2; this applies to the other browsers."
            } else {
                ""
            };
            let summary = format!(
                "{path} declares Manifest V{version}. {}{firefox} Migration guide: {MIGRATION_GUIDE}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            findings.push(rule_finding(rule, path, line, &summary)?);
        }
    }
    if let Some(keys) = manifest.get("keys").and_then(Value::as_array) {
        for entry in keys {
            let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
            let key_line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            let wanted = format!("manifest-key/{key}");
            let candidates: Vec<&Value> = applicable
                .iter()
                .filter(|rule| target(rule).1 == wanted)
                .collect();
            let preferred = if gecko { "firefox" } else { "chrome" };
            let chosen = candidates
                .iter()
                .find(|rule| target(rule).0 == preferred)
                .or_else(|| candidates.first());
            if let Some(rule) = chosen {
                let summary = format!(
                    "{path} declares \"{key}\". {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                findings.push(rule_finding(rule, path, key_line, &summary)?);
            }
        }
    }
    Ok(findings)
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    let wanted = json!({"include": ["json"]});
    let files: Vec<Value> = source_files(&context.root, &wanted, None)?
        .into_iter()
        .filter(|file| {
            let path = file.get("path").and_then(Value::as_str).unwrap_or("");
            Path::new(path).file_name().and_then(|name| name.to_str()) == Some("manifest.json")
                && !FIXTURE_DIRECTORY.is_match(path)
        })
        .collect();
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let data = load_data_file("registry/infrastructure.json")?;
    let rules: Vec<Value> = data
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|rule| {
            rule.get("purl")
                .and_then(Value::as_str)
                .is_some_and(|purl| purl.starts_with(PURL_PREFIX))
        })
        .cloned()
        .collect();
    let mut findings = Vec::new();
    for file in files {
        let absolute = file
            .get("absolutePath")
            .and_then(Value::as_str)
            .unwrap_or("");
        let path = file.get("path").and_then(Value::as_str).unwrap_or("");
        let Some(contents) = read_optional(absolute)? else {
            continue;
        };
        if let Some(manifest) = parse_browser_extensions(&contents)? {
            findings.extend(manifest_findings(&rules, path, &manifest)?);
        }
    }
    sort_findings(&mut findings)?;
    Ok(findings)
}

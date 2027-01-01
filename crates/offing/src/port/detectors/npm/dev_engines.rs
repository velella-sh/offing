//! Port of `src/detectors/npm/dev-engines.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::package_support::no_version_data_reference;
use crate::port::required::{CoreResult, js_trim};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::DetectorUnclassifiedReference;
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct DevEngine {
    pub name: String,
    pub version: String,
    pub line: f64,
}

fn member_value(entry: Option<&Value>, key: &str) -> CoreResult<Option<Value>> {
    member(entry, key)
}

pub fn dev_engine_entries(contents: &str, section: &str) -> CoreResult<Vec<DevEngine>> {
    if !contents.contains("\"devEngines\"") && !contents.contains('\\') {
        return Ok(Vec::new());
    }
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let engines =
        member(root.as_ref(), "devEngines")?.and_then(|entry| entry.get("value").cloned());
    let field = member(engines.as_ref(), section)?.and_then(|entry| entry.get("value").cloned());
    let entries: Vec<Value> = match field
        .as_ref()
        .and_then(|entry| entry.get("kind"))
        .and_then(Value::as_str)
    {
        Some("array") => field
            .as_ref()
            .and_then(|entry| entry.get("items"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        Some(_) => vec![field.unwrap_or(Value::Null)],
        None => Vec::new(),
    };
    let mut result = Vec::new();
    for entry in entries {
        let name_member = member_value(Some(&entry), "name")?;
        let Some(name_member) = name_member else {
            continue;
        };
        let name_node = name_member.get("value");
        let Some(name_text) = name_node
            .filter(|node| node.get("kind").and_then(Value::as_str) == Some("string"))
            .and_then(|node| node.get("value"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        if js_trim(name_text).is_empty() {
            continue;
        }
        let version_member = member_value(Some(&entry), "version")?;
        let version = version_member
            .as_ref()
            .and_then(|member| member.get("value"))
            .filter(|node| node.get("kind").and_then(Value::as_str) == Some("string"))
            .and_then(|node| node.get("value"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let line = version_member
            .as_ref()
            .and_then(|member| member.get("keyLine"))
            .and_then(Value::as_f64)
            .or_else(|| {
                name_node
                    .and_then(|node| node.get("line"))
                    .and_then(Value::as_f64)
            })
            .unwrap_or(0.0);
        result.push(DevEngine {
            name: name_text.to_owned(),
            version,
            line,
        });
    }
    Ok(result)
}

fn bun_package_manager(contents: &str) -> CoreResult<Vec<DevEngine>> {
    if !contents.contains("\"packageManager\"") && !contents.contains('\\') {
        return Ok(Vec::new());
    }
    let root = read_json_lines(contents, &json!({"comments": false}))?;
    let Some(field) = member(root.as_ref(), "packageManager")? else {
        return Ok(Vec::new());
    };
    let value = field.get("value");
    if value
        .and_then(|node| node.get("kind"))
        .and_then(Value::as_str)
        != Some("string")
    {
        return Ok(Vec::new());
    }
    let Some(text) = value
        .and_then(|node| node.get("value"))
        .and_then(Value::as_str)
    else {
        return Ok(Vec::new());
    };
    let Some(version) = text.strip_prefix("bun@") else {
        return Ok(Vec::new());
    };
    if semver_shim::valid(version).is_none() {
        return Ok(Vec::new());
    }
    Ok(vec![DevEngine {
        name: "bun".to_owned(),
        version: version.to_owned(),
        line: field.get("keyLine").and_then(Value::as_f64).unwrap_or(0.0),
    }])
}

pub fn other_dev_engine_findings(
    path: &str,
    contents: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
    deno_rules: &[Value],
) -> CoreResult<Vec<crate::types::DetectorFinding>> {
    let runtimes: Vec<DevEngine> = dev_engine_entries(contents, "runtime")?
        .into_iter()
        .filter(|entry| entry.name != "node" && entry.name != "nodejs")
        .collect();
    let managers = dev_engine_entries(contents, "packageManager")?;
    let bun = bun_package_manager(contents)?;
    let mut entries: Vec<(String, String, f64, &'static str)> = Vec::new();
    for entry in runtimes {
        entries.push((entry.name, entry.version, entry.line, "devEngines.runtime"));
    }
    for entry in managers {
        entries.push((
            entry.name,
            entry.version,
            entry.line,
            "devEngines.packageManager",
        ));
    }
    for entry in bun {
        entries.push((entry.name, entry.version, entry.line, "packageManager"));
    }
    let findings = Vec::new();
    let needs_deno = entries
        .iter()
        .any(|(name, _, _, _)| name == "bun" || name == "deno");
    let rules = if needs_deno { deno_rules } else { &[] };
    let mut findings = findings;
    for (name, version, line, section) in entries {
        let purl = if name == "bun" || name == "deno" {
            format!("pkg:generic/{name}")
        } else {
            name.clone()
        };
        let candidates: Vec<&Value> = rules
            .iter()
            .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(purl.as_str()))
            .collect();
        let exact = semver_shim::valid(&version);
        if exact.is_none() || candidates.is_empty() {
            let reference = if !version.is_empty() {
                format!("{name}@{version}")
            } else {
                name.clone()
            };
            unclassified.push(no_version_data_reference(path, line, &purl, &reference));
            continue;
        }
        let exact = exact.unwrap_or_default();
        for candidate in candidates {
            if rule_covers(candidate, &exact)? {
                let summary = candidate
                    .get("summary")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                findings.push(rule_finding(
                    candidate,
                    path,
                    line,
                    &format!("{section} pins {name} {version}. {summary}"),
                )?);
                break;
            }
        }
    }
    Ok(findings)
}

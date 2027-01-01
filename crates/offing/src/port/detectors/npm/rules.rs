//! Port of `src/detectors/npm/rules.ts`.

use crate::port::detectors::npm::dependency_graph::shortest_dependency_path;
use crate::port::detectors::npm::manifest::{declaration_line, declared_dependencies};
use crate::port::detectors::npm::project::NpmProject;
use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::package_support::{impact_for, js_number, optional_truthy};
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::usage::mentions::package_mentions_typed;
use crate::port::verdict::{rule_covers, rule_overlaps};
use crate::port::workspaces::usages_owned_by_owner;
use crate::types::{
    Confidence, DetectorFinding, EvidenceSource, MigrationGuidance, ReplacementRequirements,
    Severity, SourceLocation, SourceUsage,
};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static SHARED_CONFIGURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\.[^/]*|[^/]*config[^/]*|package\.json)$").expect("shared configuration")
});

#[derive(Clone, Debug)]
pub struct MatchedPackageRule {
    pub rule: Value,
    pub project: NpmProject,
    pub range: String,
    pub section: String,
    pub via: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default)]
pub struct Declared {
    pub range: String,
    pub range_is_string: bool,
    pub section: String,
}

pub fn load_package_rules() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/npm.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    prepare_package_rules(&rules)
}

pub fn prepare_package_rules(rules: &[Value]) -> CoreResult<Vec<Value>> {
    let mut result = Vec::new();
    for rule in rules {
        if !is_component_impact_rule(rule)? {
            continue;
        }
        let has_symbol = rule
            .get("usage")
            .and_then(Value::as_array)
            .is_some_and(|matchers| {
                matchers
                    .iter()
                    .any(|matcher| matcher.get("kind").and_then(Value::as_str) == Some("symbol"))
            });
        if has_symbol {
            continue;
        }
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let parsed =
            velella_ebb::purl::parse_purl(purl).map_err(|error| JsError::error(error.message))?;
        if parsed.kind != "npm" {
            continue;
        }
        let package = match parsed.namespace {
            Some(namespace) if !namespace.is_empty() => format!("{namespace}/{}", parsed.name),
            _ => parsed.name.clone(),
        };
        let mut prepared = rule.clone();
        if let Some(object) = prepared.as_object_mut() {
            object.insert("package".to_owned(), Value::String(package));
        }
        result.push(prepared);
    }
    Ok(result)
}

pub fn load_node_rules() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/nodejs.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    prepare_node_rules(&rules)
}

pub fn prepare_node_rules(rules: &[Value]) -> CoreResult<Vec<Value>> {
    let mut result = Vec::new();
    for rule in rules {
        let hints = rule.get("x-nodejs");
        let scheduled = rule.get("event").and_then(Value::as_str) == Some("scheduled-end-of-life");
        let major = hints
            .and_then(|hints| hints.get("major"))
            .and_then(Value::as_f64);
        let maximum = hints
            .and_then(|hints| hints.get("maximumMajor"))
            .and_then(Value::as_f64);
        let mut prepared = rule.clone();
        if let Some(object) = prepared.as_object_mut() {
            if let Some(major) = major {
                object.insert("major".to_owned(), json!(major));
                object.insert("scheduled".to_owned(), Value::Bool(scheduled));
                result.push(prepared);
                continue;
            }
            if let Some(maximum) = maximum {
                object.insert("maximumMajor".to_owned(), json!(maximum));
                object.insert("scheduled".to_owned(), Value::Bool(scheduled));
                result.push(prepared);
            }
        }
    }
    Ok(result)
}

fn declared_map(manifest: &Value) -> CoreResult<IndexMap<String, Declared>> {
    let declared = declared_dependencies(manifest)?;
    let mut result = IndexMap::new();
    if let Some(object) = declared.as_object() {
        for (name, entry) in object {
            let range_value = entry.get("range").cloned().unwrap_or(Value::Null);
            let range_is_string = range_value.is_string();
            let range = js_string(Some(&range_value));
            let section = entry
                .get("section")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            result.insert(
                name.clone(),
                Declared {
                    range,
                    range_is_string,
                    section,
                },
            );
        }
    }
    Ok(result)
}

fn declared_dependency_affected(
    project: &NpmProject,
    rule: &Value,
    dependency: &Declared,
) -> CoreResult<bool> {
    if !dependency.range_is_string {
        return Ok(false);
    }
    let Some(declared_range) = semver_shim::valid_range(&dependency.range) else {
        return Ok(false);
    };
    let package = rule.get("package").and_then(Value::as_str).unwrap_or("");
    let resolved: Vec<String> = project
        .resolved
        .get(package)
        .map(|versions| {
            versions
                .iter()
                .filter(|version| semver_shim::satisfies(version, &declared_range))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if !resolved.is_empty() {
        for version in resolved {
            if rule_covers(rule, &version)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    rule_overlaps(rule, &declared_range)
}

fn transitive_match(
    project: &NpmProject,
    rule: &Value,
    declared: &IndexMap<String, Declared>,
) -> CoreResult<Option<MatchedPackageRule>> {
    let package = rule.get("package").and_then(Value::as_str).unwrap_or("");
    let versions: Vec<String> = project
        .resolved
        .get(package)
        .map(|versions| versions.iter().cloned().collect())
        .unwrap_or_default();
    if versions.is_empty() {
        return Ok(None);
    }
    if let Some(vers) = rule.get("vers").and_then(Value::as_str) {
        let parsed =
            velella_ebb::vers::parse_vers(vers).map_err(|error| JsError::error(error.message))?;
        if !parsed.all {
            let mut covers = false;
            for version in &versions {
                if rule_covers(rule, version)? {
                    covers = true;
                    break;
                }
            }
            if !covers {
                return Ok(None);
            }
        }
    }
    let direct: Vec<String> = declared.keys().cloned().collect();
    let Some(via) = shortest_dependency_path(&project.graph, &direct, package) else {
        return Ok(None);
    };
    let first = via
        .first()
        .ok_or_else(|| JsError::error("missing dependency path"))?;
    let root = declared
        .get(first)
        .ok_or_else(|| JsError::error("missing direct dependency"))?;
    Ok(Some(MatchedPackageRule {
        rule: rule.clone(),
        project: project.clone(),
        range: root.range.clone(),
        section: root.section.clone(),
        via: Some(via),
    }))
}

pub fn match_package_rules(
    project: &NpmProject,
    package_rules: &[Value],
) -> CoreResult<Vec<MatchedPackageRule>> {
    let declared = declared_map(&project.manifest)?;
    let mut matched = Vec::new();
    for rule in package_rules {
        let package = rule.get("package").and_then(Value::as_str).unwrap_or("");
        let vers = rule.get("vers").and_then(Value::as_str);
        let Some(dependency) = declared.get(package) else {
            if let Some(transitive) = transitive_match(project, rule, &declared)? {
                matched.push(transitive);
            }
            continue;
        };
        if let Some(vers) = vers {
            let parsed = velella_ebb::vers::parse_vers(vers)
                .map_err(|error| JsError::error(error.message))?;
            if !parsed.all && !declared_dependency_affected(project, rule, dependency)? {
                continue;
            }
        }
        matched.push(MatchedPackageRule {
            rule: rule.clone(),
            project: project.clone(),
            range: dependency.range.clone(),
            section: dependency.section.clone(),
            via: None,
        });
    }
    Ok(matched)
}

fn mention_key(directory: &str, name: &str) -> String {
    format!("{directory}\u{0}{name}")
}

fn usages_in_directory(
    usages: &[SourceUsage],
    directory: &str,
    project_directories: &[String],
) -> Vec<SourceUsage> {
    usages
        .iter()
        .filter(|usage| {
            usages_owned_by_owner(&usage.location.path, project_directories) == directory
        })
        .cloned()
        .collect()
}

pub fn unmeasured_mentions(
    root: &str,
    matched: &[MatchedPackageRule],
    usages_by_rule: &HashMap<String, Vec<SourceUsage>>,
    project_directories: &[String],
    file_system: Option<&Value>,
) -> CoreResult<HashSet<String>> {
    let unused: Vec<&MatchedPackageRule> = matched
        .iter()
        .filter(|item| {
            let has_usage = item
                .rule
                .get("usage")
                .and_then(Value::as_array)
                .is_some_and(|usage| !usage.is_empty());
            if !has_usage {
                return false;
            }
            let usages = usages_by_rule
                .get(item.rule.get("id").and_then(Value::as_str).unwrap_or(""))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            usages_in_directory(usages, &item.project.directory, project_directories).is_empty()
        })
        .collect();
    let mut names: Vec<String> = Vec::new();
    for item in &unused {
        if let Some(package) = item.rule.get("package").and_then(Value::as_str)
            && !names.iter().any(|name| name == package)
        {
            names.push(package.to_owned());
        }
    }
    let mentions = package_mentions_typed(root, &names, file_system)?;
    let mut mentioned = HashSet::new();
    for item in &unused {
        let package = item
            .rule
            .get("package")
            .and_then(Value::as_str)
            .unwrap_or("");
        let found = mentions.get(package).map(Vec::as_slice).unwrap_or(&[]);
        let shared = found.iter().any(|entry| {
            entry
                .pointer("/location/path")
                .and_then(Value::as_str)
                .is_some_and(|path| SHARED_CONFIGURATION.is_match(path))
        });
        let owned = found.iter().any(|entry| {
            entry
                .pointer("/location/path")
                .and_then(Value::as_str)
                .is_some_and(|path| {
                    usages_owned_by_owner(path, project_directories) == item.project.directory
                })
        });
        if shared || owned {
            mentioned.insert(mention_key(&item.project.directory, package));
        }
    }
    Ok(mentioned)
}

fn rule_string<'a>(rule: &'a Value, key: &str) -> &'a str {
    rule.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn matched_rule_finding(
    root: &str,
    item: &MatchedPackageRule,
    usages_by_rule: &HashMap<String, Vec<SourceUsage>>,
    project_directories: &[String],
    mentioned: &HashSet<String>,
) -> CoreResult<DetectorFinding> {
    let rule = &item.rule;
    let project = &item.project;
    let package = rule_string(rule, "package");
    let mut resolved: Vec<String> = project
        .resolved
        .get(package)
        .map(|versions| versions.iter().cloned().collect())
        .unwrap_or_default();
    resolved.sort_by(|left, right| semver_shim::compare(left, right).unwrap_or(0).cmp(&0));
    let resolved_text = if resolved.is_empty() {
        "not found in a supported lockfile".to_owned()
    } else {
        resolved.join(", ")
    };
    let declaration_name = item
        .via
        .as_ref()
        .and_then(|via| via.first())
        .map(String::as_str)
        .unwrap_or(package);
    let line = declaration_line(&project.contents, &item.section, declaration_name)?;
    let path = relative_posix(root, &project.manifest_path)?;
    let rule_id = rule_string(rule, "id");
    let Some(all_usages) = usages_by_rule.get(rule_id) else {
        return Err(JsError::error(format!(
            "missing source-usage entry for {rule_id}"
        )));
    };
    let usages = usages_in_directory(all_usages, &project.directory, project_directories);
    let has_matchers = rule
        .get("usage")
        .and_then(Value::as_array)
        .is_some_and(|usage| !usage.is_empty());
    let measured = has_matchers
        && (!usages.is_empty() || !mentioned.contains(&mention_key(&project.directory, package)));
    let summary = match &item.via {
        Some(via) => {
            let first = via.first().map(String::as_str).unwrap_or("");
            format!(
                "{package} is not declared directly; {first} (declared in {} as {}) pulls it in; resolved: {resolved_text}. {}",
                item.section,
                item.range,
                rule_string(rule, "summary")
            )
        }
        None => format!(
            "{package} is declared in {} as {}; resolved: {resolved_text}. {}",
            item.section,
            item.range,
            rule_string(rule, "summary")
        ),
    };
    let severity: Severity =
        serde_json::from_value(rule.get("severity").cloned().unwrap_or(Value::Null))
            .map_err(|error| JsError::error(error.to_string()))?;
    let sources: Vec<EvidenceSource> = serde_json::from_value(
        rule.get("sources")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
    )
    .map_err(|error| JsError::error(error.to_string()))?;
    Ok(DetectorFinding {
        id: format!("{rule_id}:{path}:{}", js_number(line)),
        rule_id: rule_id.to_owned(),
        title: rule_string(rule, "title").to_owned(),
        summary,
        severity,
        confidence: Some(if resolved.is_empty() {
            Confidence::Range
        } else {
            Confidence::InferredFromLock
        }),
        location: SourceLocation {
            path,
            line: Some(line),
            column: None,
            json_pointer: None,
        },
        dependency_path: item.via.clone(),
        replacement: optional_truthy(rule, "replacement")?,
        requires: optional_truthy::<ReplacementRequirements>(rule, "requires")?,
        deadline: optional_truthy(rule, "deadline")?,
        support: None,
        sources,
        advisory_ids: None,
        usages: if measured { Some(usages.clone()) } else { None },
        impact: if measured {
            Some(impact_for(&usages))
        } else {
            None
        },
        migration: optional_truthy::<MigrationGuidance>(rule, "migration")?,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

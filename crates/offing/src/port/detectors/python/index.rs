//! Port of `src/detectors/python/index.ts`.

use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, impact_for, js_number,
};
use crate::port::detectors::python::notebooks::{notebook_usages, scan_notebooks};
use crate::port::detectors::python::project::{scan_project, share_root_lockfile};
use crate::port::detectors::python::rules::load_rules;
use crate::port::detectors::python::scripts::scan_scripts;
use crate::port::detectors::python::shared::normalize_package_name;
use crate::port::detectors::python::types::{
    Declaration, DirectDependency, NotebookLocation, ProjectScan,
};
use crate::port::forecast_version::with_forecast_version;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::verdict::rule_covers;
use crate::port::workspaces::{discover_python_workspaces, usages_owned_by_owner};
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, SourceLocation, SourceUsage,
    SourceUsageAnalysis, SourceUsageContract,
};
use indexmap::IndexMap;
use regex::Regex;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::LazyLock;

static VERSION_PAIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:python[-_ ]*)?([0-9]+)\.([0-9]+)").expect("version pair"));
static LOWER_BOUND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|,)\s*(?:>=|>|~=|===?|\^|~)?\s*([0-9]+)\.([0-9]+)").expect("lower bound")
});
static PYTHON_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^python-[0-9]+\.[0-9]+(?:\.[0-9]+)?$").expect("python prefix")
});
static RANGE_FLOOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|,)\s*(?:>=|>|~=|===?|\^|~)?\s*[0-9]+\.[0-9]+").expect("range floor")
});
static RANGE_BOUND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:<|==)").expect("range bound"));
static PIN_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:python[-_ ]*)?([0-9]+\.[0-9]+(?:\.[0-9]+)?)$").expect("pin version")
});

fn version_pair(value: &str) -> Option<(i64, i64)> {
    let found = VERSION_PAIR.captures(value)?;
    let major = found.get(1)?.as_str().parse::<i64>().ok()?;
    let minor = found.get(2)?.as_str().parse::<i64>().ok()?;
    Some((major, minor))
}

fn unsupported_version(value: &str, maximum_version: &str) -> Option<(i64, i64)> {
    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for found in LOWER_BOUND.captures_iter(value) {
        let Some(major) = found.get(1).and_then(|m| m.as_str().parse::<i64>().ok()) else {
            continue;
        };
        let Some(minor) = found.get(2).and_then(|m| m.as_str().parse::<i64>().ok()) else {
            continue;
        };
        pairs.push((major, minor));
    }
    pairs.sort_by(|left, right| {
        if left.0 == right.0 {
            right.1.cmp(&left.1)
        } else {
            right.0.cmp(&left.0)
        }
    });
    let candidate = pairs.first().copied().or_else(|| {
        if PYTHON_PREFIX.is_match(value) {
            version_pair(value)
        } else {
            None
        }
    });
    let maximum = version_pair(maximum_version)?;
    let candidate = candidate?;
    if candidate.0 < maximum.0 || (candidate.0 == maximum.0 && candidate.1 <= maximum.1) {
        Some(candidate)
    } else {
        None
    }
}

pub fn stays_on_scheduled_line_value(kind: &str, value: &str, line: (i64, i64)) -> bool {
    if kind == "compatibility range" && !RANGE_FLOOR.is_match(value) {
        return false;
    }
    let Some(pair) = version_pair(value) else {
        return false;
    };
    if pair != line {
        return false;
    }
    kind != "compatibility range" || RANGE_BOUND.is_match(value)
}

pub fn stays_on_scheduled_line(declaration: &Value, line: &Value) -> CoreResult<bool> {
    let kind = declaration
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("");
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let items = line.as_array().cloned().unwrap_or_default();
    let major = items.first().and_then(Value::as_f64).unwrap_or(0.0) as i64;
    let minor = items.get(1).and_then(Value::as_f64).unwrap_or(0.0) as i64;
    Ok(stays_on_scheduled_line_value(kind, value, (major, minor)))
}

fn version_matches(rule: &Value, version: &str) -> bool {
    matches!(rule_covers(rule, version), Ok(true))
}

fn covers_dependency(rule: &Value, project: &ProjectScan) -> CoreResult<bool> {
    let Some(range) = rule.get("vers").and_then(Value::as_str) else {
        return Ok(true);
    };
    let parsed = velella_ebb::vers::parse_vers_lenient(range)
        .map_err(|error| JsError::error(error.message))?;
    if parsed.all {
        return Ok(true);
    }
    let package = rule.get("package").and_then(Value::as_str).unwrap_or("");
    let normalized = normalize_package_name(package);
    let Some(versions) = project.resolved.get(&normalized) else {
        return Ok(false);
    };
    Ok(versions
        .iter()
        .any(|version| version_matches(rule, version)))
}

fn sorted_runtime_rules(rules: &[Value]) -> Vec<Value> {
    let mut runtime: Vec<Value> = rules
        .iter()
        .filter(|rule| rule.get("kind").and_then(Value::as_str) == Some("runtime"))
        .cloned()
        .collect();
    runtime.sort_by(|left, right| {
        let left_pair = left
            .get("maximumVersion")
            .and_then(Value::as_str)
            .and_then(version_pair)
            .unwrap_or((0, 0));
        let right_pair = right
            .get("maximumVersion")
            .and_then(Value::as_str)
            .and_then(version_pair)
            .unwrap_or((0, 0));
        left_pair.cmp(&right_pair)
    });
    runtime
}

fn covered_version(declaration: &Declaration, rule: &Value) -> Option<Vec<f64>> {
    let maximum = rule
        .get("maximumVersion")
        .and_then(Value::as_str)
        .unwrap_or("");
    let scheduled = rule
        .get("scheduled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !scheduled {
        return unsupported_version(&declaration.value, maximum)
            .map(|(major, minor)| vec![major as f64, minor as f64]);
    }
    if declaration.kind == "Trove classifier" {
        return None;
    }
    let line = version_pair(maximum)?;
    stays_on_scheduled_line_value(&declaration.kind, &declaration.value, line)
        .then(|| vec![line.0 as f64, line.1 as f64])
}

fn cell_note(notebook: Option<&NotebookLocation>) -> String {
    match notebook.and_then(|notebook| notebook.cell.map(|cell| (cell, notebook))) {
        Some((cell, notebook)) => {
            let cell_line = notebook
                .cell_line
                .map(js_number)
                .unwrap_or_else(|| "undefined".to_owned());
            format!(" Notebook cell {}, line {cell_line}.", js_number(cell))
        }
        None => String::new(),
    }
}

fn optional_truthy<T: DeserializeOwned>(rule: &Value, key: &str) -> CoreResult<Option<T>> {
    let Some(value) = rule.get(key) else {
        return Ok(None);
    };
    if !crate::port::detectors::package_support::json_truthy(Some(value)) {
        return Ok(None);
    }
    serde_json::from_value(value.clone())
        .map(Some)
        .map_err(|error| JsError::error(error.to_string()))
}

fn rule_severity(rule: &Value) -> CoreResult<crate::types::Severity> {
    serde_json::from_value(rule.get("severity").cloned().unwrap_or(Value::Null))
        .map_err(|error| JsError::error(error.to_string()))
}

fn rule_sources(rule: &Value) -> CoreResult<Vec<crate::types::EvidenceSource>> {
    serde_json::from_value(
        rule.get("sources")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
    )
    .map_err(|error| JsError::error(error.to_string()))
}

fn rule_string<'a>(rule: &'a Value, key: &str) -> &'a str {
    rule.get(key).and_then(Value::as_str).unwrap_or("")
}

fn runtime_finding(
    root: &str,
    declaration: &Declaration,
    rule: &Value,
    version: &[f64],
) -> CoreResult<DetectorFinding> {
    let rule_sev = rule_string(rule, "severity");
    let kernel_severity = if rule_sev == "low" { "low" } else { "medium" };
    let severity_text = match declaration.kind.as_str() {
        "pinned runtime" => rule_sev,
        "notebook kernel" => kernel_severity,
        _ => "medium",
    };
    let path = relative_posix(root, &declaration.path)?;
    let identity = declaration
        .identity
        .as_ref()
        .map(|identity| format!(":{identity}"))
        .unwrap_or_default();
    let id = format!(
        "{}:{path}:{}{}",
        rule_string(rule, "id"),
        js_number(declaration.line),
        identity
    );
    let version_text = version
        .iter()
        .map(|part| js_number(*part))
        .collect::<Vec<_>>()
        .join(".");
    let summary = format!(
        "{} {} includes Python {version_text}. {}{}",
        declaration.kind,
        declaration.value,
        rule_string(rule, "summary"),
        cell_note(declaration.notebook.as_ref())
    );
    let severity: crate::types::Severity =
        serde_json::from_value(Value::String(severity_text.to_owned()))
            .map_err(|error| JsError::error(error.to_string()))?;
    let finding = DetectorFinding {
        id,
        rule_id: rule_string(rule, "id").to_owned(),
        title: rule_string(rule, "title").to_owned(),
        summary,
        severity,
        confidence: None,
        location: SourceLocation {
            path,
            line: Some(declaration.line),
            column: None,
            json_pointer: declaration
                .notebook
                .as_ref()
                .map(|notebook| notebook.json_pointer.clone()),
        },
        dependency_path: None,
        replacement: optional_truthy(rule, "replacement")?,
        requires: None,
        deadline: optional_truthy(rule, "deadline")?,
        support: None,
        sources: rule_sources(rule)?,
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: optional_truthy(rule, "migration")?,
        effort: None,
        packages: None,
        affected_packages: None,
    };
    let pin = if matches!(
        declaration.kind.as_str(),
        "pinned runtime" | "notebook kernel"
    ) {
        PIN_VERSION
            .captures(&declaration.value)
            .and_then(|found| found.get(1))
            .map(|value| value.as_str().to_owned())
    } else {
        None
    };
    let forecast = pin.unwrap_or(version_text);
    let value =
        serde_json::to_value(&finding).map_err(|error| JsError::error(error.to_string()))?;
    with_forecast_version(&value, Some(&forecast))?;
    Ok(finding)
}

fn runtime_findings(
    root: &str,
    rules: &[Value],
    projects: &[ProjectScan],
) -> CoreResult<Vec<DetectorFinding>> {
    let runtime_rules = sorted_runtime_rules(rules);
    let mut findings = Vec::new();
    for project in projects {
        for declaration in &project.declarations {
            for rule in &runtime_rules {
                let Some(version) = covered_version(declaration, rule) else {
                    continue;
                };
                findings.push(runtime_finding(root, declaration, rule, &version)?);
                break;
            }
        }
    }
    Ok(findings)
}

fn package_finding(
    root: &str,
    rule: &Value,
    dependency: &DirectDependency,
    resolved: &[String],
    owned: &[SourceUsage],
) -> CoreResult<DetectorFinding> {
    let path = relative_posix(root, &dependency.path)?;
    let job = if dependency.constraint.is_empty() {
        "unconstrained".to_owned()
    } else {
        dependency.constraint.clone()
    };
    let resolved_text = if resolved.is_empty() {
        "not found in a supported lockfile".to_owned()
    } else {
        resolved.join(", ")
    };
    let usage_declared = rule
        .get("usage")
        .and_then(Value::as_array)
        .is_some_and(|usage| !usage.is_empty());
    Ok(DetectorFinding {
        id: format!(
            "{}:{path}:{}",
            rule_string(rule, "id"),
            js_number(dependency.line)
        ),
        rule_id: rule_string(rule, "id").to_owned(),
        title: rule_string(rule, "title").to_owned(),
        summary: format!(
            "{} is declared as {job}; resolved: {resolved_text}. {}{}",
            dependency.name,
            rule_string(rule, "summary"),
            cell_note(dependency.notebook.as_ref())
        ),
        severity: rule_severity(rule)?,
        confidence: None,
        location: SourceLocation {
            path,
            line: Some(dependency.line),
            column: None,
            json_pointer: dependency
                .notebook
                .as_ref()
                .map(|notebook| notebook.json_pointer.clone()),
        },
        dependency_path: None,
        replacement: optional_truthy(rule, "replacement")?,
        requires: optional_truthy(rule, "requires")?,
        deadline: optional_truthy(rule, "deadline")?,
        support: None,
        sources: rule_sources(rule)?,
        advisory_ids: None,
        usages: if usage_declared {
            Some(owned.to_vec())
        } else {
            None
        },
        impact: if usage_declared {
            Some(impact_for(owned))
        } else {
            None
        },
        migration: optional_truthy(rule, "migration")?,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn usage_matchers(rule: &Value) -> CoreResult<Vec<crate::types::UsageMatcher>> {
    let Some(usage) = rule.get("usage").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    usage
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value(value).map_err(|error| JsError::error(error.to_string()))
        })
        .collect()
}

fn usages_owned_by_typed(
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

fn package_findings(
    root: &str,
    rules: &[Value],
    projects: &[ProjectScan],
    notebooks: &[crate::port::detectors::python::notebooks::NotebookScan],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<Vec<DetectorFinding>> {
    let mut scopes: Vec<(&ProjectScan, bool)> =
        projects.iter().map(|project| (project, true)).collect();
    scopes.extend(notebooks.iter().map(|notebook| (&notebook.project, false)));
    let mut matched_package_rules = Vec::new();
    for rule in rules {
        if rule.get("kind").and_then(Value::as_str) != Some("package") {
            continue;
        }
        let package =
            normalize_package_name(rule.get("package").and_then(Value::as_str).unwrap_or(""));
        let mut matches = false;
        for (project, _) in &scopes {
            if project.dependencies.contains_key(&package) && covers_dependency(rule, project)? {
                matches = true;
                break;
            }
        }
        if matches {
            matched_package_rules.push(rule.clone());
        }
    }
    let mut contracts = Vec::new();
    for rule in &matched_package_rules {
        contracts.push(SourceUsageContract {
            id: rule_string(rule, "id").to_owned(),
            matchers: usage_matchers(rule)?,
        });
    }
    let mut usages: IndexMap<String, Vec<SourceUsage>> = IndexMap::new();
    if !contracts.is_empty() {
        let analyses: Vec<SourceUsageAnalysis> = boundary.analyze(root, &contracts, None)?;
        for analysis in analyses {
            usages.insert(analysis.contract_id, analysis.usages);
        }
    }
    for (id, found) in notebook_usages(notebooks, &contracts, boundary)? {
        let Some(target) = usages.get_mut(&id) else {
            return Err(JsError::error(format!(
                "missing source-usage entry for {id}"
            )));
        };
        target.extend(found);
    }
    let project_directories: Vec<String> = projects
        .iter()
        .map(|project| project.directory.clone())
        .collect();
    let mut findings = Vec::new();
    for (project, is_project_scope) in scopes {
        for rule in &matched_package_rules {
            let package =
                normalize_package_name(rule.get("package").and_then(Value::as_str).unwrap_or(""));
            let Some(dependency) = project.dependencies.get(&package) else {
                continue;
            };
            if !covers_dependency(rule, project)? {
                continue;
            }
            let mut resolved: Vec<String> = project
                .resolved
                .get(&dependency.name)
                .map(|versions| versions.iter().cloned().collect())
                .unwrap_or_default();
            resolved.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
            let id = rule_string(rule, "id");
            let Some(all) = usages.get(id) else {
                return Err(JsError::error(format!(
                    "missing source-usage entry for {id}"
                )));
            };
            let owned = if is_project_scope {
                usages_owned_by_typed(all, &project.directory, &project_directories)
            } else {
                all.iter()
                    .filter(|usage| usage.location.path == project.directory)
                    .cloned()
                    .collect()
            };
            findings.push(package_finding(root, rule, dependency, &resolved, &owned)?);
        }
    }
    Ok(findings)
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let mut unclassified = Vec::new();
    let member_directories = discover_python_workspaces(&context.root)?;
    let mut directory_list = vec![String::new()];
    directory_list.extend(member_directories);
    let mut projects = Vec::new();
    for directory in &directory_list {
        if let Some(project) = scan_project(&context.root, directory, &mut unclassified)? {
            projects.push(project);
        }
    }
    let notebooks = scan_notebooks(&context.root, &mut unclassified)?;
    let scripts = scan_scripts(&context.root, &mut unclassified)?;
    if projects.len() + notebooks.len() + scripts.len() == 0 {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified,
        });
    }
    share_root_lockfile(&context.root, &mut projects)?;
    projects.extend(scripts);
    let mut runtime_projects: Vec<&ProjectScan> = projects.iter().collect();
    runtime_projects.extend(notebooks.iter().map(|notebook| &notebook.project));
    let owned_runtime_projects: Vec<ProjectScan> = runtime_projects.into_iter().cloned().collect();
    let runtime = runtime_findings(&context.root, rules, &owned_runtime_projects)?;
    let packages = package_findings(&context.root, rules, &projects, &notebooks, boundary)?;
    let mut findings = runtime;
    findings.extend(packages);
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn python_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(python_detector_analyze(context)?.findings)
}

pub fn python_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = load_rules()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn python_detector_inputs() -> Value {
    serde_json::json!({
        "extensions": [".ipynb"],
        "fileNames": [
            "pyproject.toml",
            ".python-version",
            "runtime.txt",
            ".tool-versions",
            "mise.toml",
            ".mise.toml",
            "environment.yml",
            "environment.yaml",
            "setup.cfg",
            "setup.py",
            "tox.ini",
            "uv.lock",
            "poetry.lock",
            "pdm.lock",
            "Pipfile.lock",
            "requirements*.txt",
        ],
        "sourceExtensions": [".py", ".ini", ".cfg"],
    })
}

pub fn python_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(serde_json::json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "version": "5",
        "id": "python",
        "inputs": python_detector_inputs(),
    }))
}

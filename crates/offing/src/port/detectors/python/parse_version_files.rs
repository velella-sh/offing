//! Port of `src/detectors/python/parse-version-files.ts`.

use crate::port::detectors::package_support::{mise_declarations_with, resolve_path};
use crate::port::detectors::python::shared::{
    add_dependency, add_exact_pin, js_split_lines, parse_requirement,
};
use crate::port::detectors::python::types::{Declaration, Dependencies, ResolvedVersions};
use crate::port::detectors::read_optional::read_optional;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, js_trim};
use crate::port::version_files::conda::parse_conda_environment;
use crate::port::version_files::mise::{MISE_FILES, no_version_data};
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use crate::types::DetectorUnclassifiedReference;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const PYTHON_PURL: &str = "pkg:generic/python";
static PYTHON_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:python-)?[0-9]+\.[0-9]+(?:\.[0-9]+)?$").expect("python version")
});
static CONDA_VERSION_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+\.[0-9]+").expect("conda version prefix"));
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#.*$").expect("comment"));

pub fn collect_version_files(
    root: &str,
    project_root: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations = Vec::new();
    for name in [".python-version", "runtime.txt"] {
        let path = resolve_path(project_root, &[name]);
        let contents = read_optional(&path)?.unwrap_or_default();
        for (index, raw_line) in js_split_lines(&contents).into_iter().enumerate() {
            let stripped = COMMENT.replace(raw_line, "");
            let value = js_trim(&stripped).to_owned();
            if PYTHON_VERSION.is_match(&value) {
                declarations.push(Declaration {
                    path: path.clone(),
                    line: (index + 1) as f64,
                    value,
                    kind: "pinned runtime".to_owned(),
                    identity: None,
                    notebook: None,
                });
            }
        }
    }
    let tool_versions_path = resolve_path(project_root, &[".tool-versions"]);
    let tool_versions = read_optional(&tool_versions_path)?.unwrap_or_default();
    for entry in parse_tool_version_entries(&tool_versions, Some(&json!({"spacedComments": true})))?
    {
        let tool = entry.get("tool").and_then(Value::as_str).unwrap_or("");
        let tail = entry.get("tail").and_then(Value::as_str).unwrap_or("");
        if tool.to_lowercase() == "python" && !tail.is_empty() {
            declarations.push(Declaration {
                path: tool_versions_path.clone(),
                line: entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
                value: tail.to_owned(),
                kind: "pinned runtime".to_owned(),
                identity: None,
                notebook: None,
            });
        }
    }
    for name in MISE_FILES {
        let path = resolve_path(project_root, &[name]);
        let Some(contents) = read_optional(&path)? else {
            continue;
        };
        let relative = relative_posix(root, &path)?;
        let pins = mise_declarations_with(
            &relative,
            &contents,
            |purl, value, line| {
                if purl != PYTHON_PURL {
                    return None;
                }
                Some(if PYTHON_VERSION.is_match(value) {
                    vec![json!({"value": value, "line": line})]
                } else {
                    Vec::new()
                })
            },
            unclassified,
        )?;
        for pin in pins {
            declarations.push(Declaration {
                path: path.clone(),
                line: pin.get("line").and_then(Value::as_f64).unwrap_or(0.0),
                value: pin
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                kind: "pinned runtime".to_owned(),
                identity: None,
                notebook: None,
            });
        }
    }
    Ok(declarations)
}

pub fn collect_conda_environment(
    root: &str,
    project_root: &str,
    dependencies: &mut Dependencies,
    resolved: &mut ResolvedVersions,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations = Vec::new();
    for name in ["environment.yml", "environment.yaml"] {
        let path = resolve_path(project_root, &[name]);
        let Some(contents) = read_optional(&path)? else {
            continue;
        };
        let environment = parse_conda_environment(&contents);
        let relative = relative_posix(root, &path)?;
        for python in environment.python {
            if !CONDA_VERSION_PREFIX.is_match(&python.version)
                || matches!(python.operator.as_str(), "<" | "<=" | "!=")
            {
                unclassified.push(no_version_data(
                    &relative,
                    python.line as f64,
                    PYTHON_PURL,
                    &python.raw,
                )?);
                continue;
            }
            let pinned = matches!(python.operator.as_str(), "" | "=" | "==")
                && !python.version.contains(',');
            let value = if pinned {
                python.version.clone()
            } else {
                let operator = if python.operator == "=" {
                    "=="
                } else {
                    python.operator.as_str()
                };
                format!("{operator}{}", python.version)
            };
            declarations.push(Declaration {
                path: path.clone(),
                line: python.line as f64,
                value,
                kind: if pinned {
                    "pinned runtime".to_owned()
                } else {
                    "compatibility range".to_owned()
                },
                identity: None,
                notebook: None,
            });
        }
        for pip in environment.pip {
            let Some((name, constraint)) = parse_requirement(&pip.raw) else {
                continue;
            };
            add_dependency(
                dependencies,
                &path,
                &contents,
                &name,
                &constraint,
                Some(pip.line as f64),
            );
            add_exact_pin(resolved, &name, &constraint);
        }
    }
    Ok(declarations)
}

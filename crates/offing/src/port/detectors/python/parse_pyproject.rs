//! Port of `src/detectors/python/parse-pyproject.ts`.

use crate::port::detectors::python::classifiers::classifier_declarations;
use crate::port::detectors::python::shared::{
    add_dependency, add_exact_pin, js_split_lines, line_containing, normalize_package_name,
    parse_requirement, toml_serialized_json,
};
use crate::port::detectors::python::types::{Declaration, Dependencies, ResolvedVersions};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static POETRY_PYTHON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*python\s*=").expect("poetry python"));

fn as_object(value: Option<&Value>) -> Option<&serde_json::Map<String, Value>> {
    value.and_then(Value::as_object)
}

pub fn add_requirement_list(
    target: &mut Dependencies,
    path: &str,
    contents: &str,
    values: Option<&Value>,
    resolved: &mut ResolvedVersions,
) {
    let Some(Value::Array(items)) = values else {
        return;
    };
    for value in items {
        let Some(text) = value.as_str() else {
            continue;
        };
        if let Some((name, constraint)) = parse_requirement(text) {
            add_dependency(target, path, contents, &name, &constraint, None);
            add_exact_pin(resolved, &name, &constraint);
        }
    }
}

fn add_poetry_table(value: Option<&Value>, target: &mut Dependencies, path: &str, contents: &str) {
    let Some(table) = value.and_then(Value::as_object) else {
        return;
    };
    for (name, constraint) in table {
        if normalize_package_name(name) == "python" {
            continue;
        }
        let rendered = match constraint {
            Value::String(text) => text.clone(),
            other => toml_serialized_json(other),
        };
        add_dependency(target, path, contents, name, &rendered, None);
    }
}

pub fn collect_pyproject_dependencies(
    path: &str,
    contents: &str,
    document: &Value,
    target: &mut Dependencies,
    resolved: &mut ResolvedVersions,
) {
    let project = as_object(document.get("project"));
    add_requirement_list(
        target,
        path,
        contents,
        project.and_then(|project| project.get("dependencies")),
        resolved,
    );
    if let Some(optional) = project
        .and_then(|project| project.get("optional-dependencies"))
        .and_then(Value::as_object)
    {
        for values in optional.values() {
            add_requirement_list(target, path, contents, Some(values), resolved);
        }
    }
    let poetry = as_object(document.get("tool"))
        .and_then(|tool| tool.get("poetry"))
        .and_then(Value::as_object);
    if let Some(poetry) = poetry {
        add_poetry_table(poetry.get("dependencies"), target, path, contents);
        add_poetry_table(poetry.get("dev-dependencies"), target, path, contents);
        if let Some(groups) = poetry.get("group").and_then(Value::as_object) {
            for group in groups.values() {
                add_poetry_table(
                    group
                        .as_object()
                        .and_then(|group| group.get("dependencies")),
                    target,
                    path,
                    contents,
                );
            }
        }
    }
}

pub fn poetry_python_line(contents: &str) -> f64 {
    for (index, line) in js_split_lines(contents).into_iter().enumerate() {
        if POETRY_PYTHON.is_match(line) {
            return (index + 1) as f64;
        }
    }
    line_containing(contents, "python")
}

pub fn collect_pyproject_runtime(
    path: &str,
    contents: &str,
    document: &Value,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations = Vec::new();
    let project_value = as_object(document.get("project"))
        .and_then(|project| project.get("requires-python"))
        .and_then(Value::as_str);
    if let Some(value) = project_value {
        declarations.push(Declaration {
            path: path.to_owned(),
            line: line_containing(contents, "requires-python"),
            value: value.to_owned(),
            kind: "compatibility range".to_owned(),
            identity: None,
            notebook: None,
        });
    }
    let poetry_python = as_object(document.get("tool"))
        .and_then(|tool| tool.get("poetry"))
        .and_then(Value::as_object)
        .and_then(|poetry| poetry.get("dependencies"))
        .and_then(Value::as_object)
        .and_then(|dependencies| dependencies.get("python"))
        .and_then(Value::as_str);
    if let Some(value) = poetry_python {
        declarations.push(Declaration {
            path: path.to_owned(),
            line: poetry_python_line(contents),
            value: value.to_owned(),
            kind: "compatibility range".to_owned(),
            identity: None,
            notebook: None,
        });
    }
    declarations.extend(classifier_declarations(path, contents, document)?);
    Ok(declarations)
}

//! Port of `src/detectors/java/parse-pom.ts`.

use super::parse_pins::jdk_declaration;
use super::xml::{XmlElement, child, children, is_js_whitespace, parse_xml};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;

static COORDINATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_.-]+$").expect("coordinate"));

fn is_property(name: &str) -> bool {
    matches!(
        name,
        "maven.compiler.release"
            | "maven.compiler.source"
            | "maven.compiler.target"
            | "java.version"
    )
}

fn is_compiler_setting(name: &str) -> bool {
    matches!(name, "release" | "source" | "target")
}

fn plugin_declarations(project: &XmlElement) -> CoreResult<Vec<Value>> {
    let mut found = Vec::new();
    let Some(build) = child(project, "build") else {
        return Ok(found);
    };
    let management = child(build, "pluginManagement");
    let lists = [
        child(build, "plugins"),
        management.and_then(|element| child(element, "plugins")),
    ];
    for plugins in lists {
        let Some(plugins) = plugins else {
            continue;
        };
        for plugin in children(plugins, "plugin") {
            if child(plugin, "artifactId").map(|item| item.text.as_str())
                != Some("maven-compiler-plugin")
            {
                continue;
            }
            let Some(configuration) = child(plugin, "configuration") else {
                continue;
            };
            for setting in &configuration.children {
                if !is_compiler_setting(&setting.name) {
                    continue;
                }
                if let Some(declaration) =
                    jdk_declaration(&json!("compile-level"), &setting.text, setting.line as f64)?
                {
                    found.push(declaration);
                }
            }
        }
    }
    Ok(found)
}

fn dependency_declarations(project: &XmlElement) -> Vec<Value> {
    let mut found = Vec::new();
    let Some(dependencies) = child(project, "dependencies") else {
        return found;
    };
    for dependency in children(dependencies, "dependency") {
        let group = child(dependency, "groupId");
        let artifact = child(dependency, "artifactId");
        let version = child(dependency, "version");
        let (Some(group), Some(artifact), Some(version)) = (group, artifact, version) else {
            continue;
        };
        if !COORDINATE.is_match(&group.text) || !COORDINATE.is_match(&artifact.text) {
            continue;
        }
        if version.text.is_empty()
            || version.text.contains("${")
            || version.text.chars().any(is_js_whitespace)
        {
            continue;
        }
        found.push(json!({
            "kind": "dependency",
            "group": group.text,
            "artifact": artifact.text,
            "version": version.text,
            "line": version.line,
        }));
    }
    found
}

pub fn parse_pom(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let Some(project) = parse_xml(contents) else {
        return Ok(Vec::new());
    };
    if project.name != "project" {
        return Ok(Vec::new());
    }

    let mut found = Vec::new();
    if let Some(properties) = child(&project, "properties") {
        for property in &properties.children {
            if !is_property(&property.name) {
                continue;
            }
            if let Some(declaration) = jdk_declaration(
                &json!("compile-level"),
                &property.text,
                property.line as f64,
            )? {
                found.push(declaration);
            }
        }
    }
    found.extend(plugin_declarations(&project)?);
    found.extend(dependency_declarations(&project));
    found.sort_by(|left, right| {
        let left_line = left.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let right_line = right.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        left_line
            .partial_cmp(&right_line)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(found)
}

//! Port of `src/detectors/python/parse-lockfiles.ts`.

use crate::port::detectors::package_support::{replace_lone_surrogates, resolve_path};
use crate::port::detectors::python::shared::{add_resolved, parse_toml_document_typed};
use crate::port::detectors::python::types::ResolvedVersions;
use crate::port::detectors::read_optional::read_optional;
use crate::port::required::CoreResult;
use serde_json::Value;

pub fn collect_toml_lock(contents: &str, target: &mut ResolvedVersions) {
    let Some(document) = parse_toml_document_typed(contents) else {
        return;
    };
    let packages = document.get("package").or_else(|| document.get("packages"));
    let Some(Value::Array(packages)) = packages else {
        return;
    };
    for value in packages {
        let Some(metadata) = value.as_object() else {
            continue;
        };
        let Some(name) = metadata.get("name").and_then(Value::as_str) else {
            continue;
        };
        add_resolved(
            target,
            name,
            metadata.get("version").unwrap_or(&Value::Null),
        );
    }
}

pub fn collect_pipfile_lock(contents: &str, target: &mut ResolvedVersions) {
    let normalized = replace_lone_surrogates(contents);
    let Ok(Value::Object(document)) = serde_json::from_str::<Value>(&normalized) else {
        return;
    };
    for section_name in ["default", "develop"] {
        let Some(Value::Object(section)) = document.get(section_name) else {
            continue;
        };
        for (name, value) in section {
            let metadata = value.as_object();
            add_resolved(
                target,
                name,
                metadata
                    .and_then(|metadata| metadata.get("version"))
                    .unwrap_or(&Value::Null),
            );
        }
    }
}

pub fn collect_lockfiles(root: &str, target: &mut ResolvedVersions) -> CoreResult<()> {
    let mut files: Vec<(&str, Option<String>)> = Vec::new();
    for name in ["uv.lock", "poetry.lock", "pdm.lock", "Pipfile.lock"] {
        let contents = read_optional(&resolve_path(root, &[name]))?;
        files.push((name, contents));
    }
    for (name, contents) in files {
        let Some(contents) = contents else {
            continue;
        };
        if contents.is_empty() {
            continue;
        }
        if name == "Pipfile.lock" {
            collect_pipfile_lock(&contents, target);
        } else {
            collect_toml_lock(&contents, target);
        }
    }
    Ok(())
}

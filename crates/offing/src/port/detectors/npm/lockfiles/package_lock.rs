//! Port of `src/detectors/npm/lockfiles/package-lock.ts`.

use crate::port::detectors::npm::lockfiles::shared::{
    LockData, add_edges, add_resolved, js_object_entries,
};
use crate::port::detectors::package_support::{json_truthy, replace_lone_surrogates};
use crate::port::required::{CoreResult, JsError, js_string};
use serde_json::Value;

pub fn package_name_from_node_modules_path(path: &str) -> Option<String> {
    let marker = "node_modules/";
    let index = path.rfind(marker)?;
    Some(path[index + marker.len()..].to_owned())
}

fn visit(dependencies: Option<&Value>, data: &mut LockData) {
    for (name, raw_metadata) in js_object_entries(dependencies) {
        if !matches!(raw_metadata, Value::Object(_) | Value::Array(_)) {
            continue;
        }
        add_resolved(
            &mut data.versions,
            &name,
            raw_metadata.get("version").unwrap_or(&Value::Null),
        );
        add_edges(&mut data.graph, &name, &[raw_metadata.get("requires")]);
        visit(raw_metadata.get("dependencies"), data);
    }
}

pub fn parse_package_lock(contents: &str, data: &mut LockData) -> CoreResult<()> {
    let normalized = replace_lone_surrogates(contents);
    let Ok(lock) = serde_json::from_str::<Value>(&normalized) else {
        return Ok(());
    };
    let Some(lock) = lock.as_object() else {
        return Ok(());
    };
    for (path, raw_metadata) in js_object_entries(lock.get("packages")) {
        if raw_metadata.is_null() {
            return Err(JsError::type_error(
                "Cannot read properties of null (reading 'name')",
            ));
        }
        let name = match raw_metadata.get("name") {
            None | Some(Value::Null) => {
                package_name_from_node_modules_path(&path).filter(|name| !name.is_empty())
            }
            Some(value) if !json_truthy(Some(value)) => None,
            Some(value) => Some(js_string(Some(value))),
        };
        let Some(name) = name else {
            continue;
        };
        add_resolved(
            &mut data.versions,
            &name,
            raw_metadata.get("version").unwrap_or(&Value::Null),
        );
        add_edges(
            &mut data.graph,
            &name,
            &[
                raw_metadata.get("dependencies"),
                raw_metadata.get("optionalDependencies"),
            ],
        );
    }
    visit(lock.get("dependencies"), data);
    Ok(())
}

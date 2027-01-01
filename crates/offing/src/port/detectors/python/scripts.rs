//! Port of `src/detectors/python/scripts.ts`.

use crate::port::detectors::python::parse_pyproject::{
    collect_pyproject_dependencies, collect_pyproject_runtime,
};
use crate::port::detectors::python::script_block::{script_block, script_toml};
use crate::port::detectors::python::shared::parse_toml_document_typed;
use crate::port::detectors::python::types::ProjectScan;
use crate::port::required::CoreResult;
use crate::port::source_files::source_file_entries;
use crate::types::{DetectorUnclassifiedReference, SourceLocation};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static SKIPPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)(?:fixtures|__fixtures__|testdata|vendor)/").expect("skipped")
});

pub fn scan_scripts(
    root: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<ProjectScan>> {
    let mut scripts = Vec::new();
    let files = source_file_entries(
        root,
        &json!({"include": ["python"], "stopAtFirst": false}),
        None,
    )?;
    for file in files.as_array().cloned().unwrap_or_default() {
        let path = file.get("path").and_then(Value::as_str).unwrap_or("");
        let absolute_path = file
            .get("absolutePath")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if SKIPPED.is_match(path) {
            continue;
        }
        let contents = std::fs::read(&absolute_path)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        let block = if contents.contains("# /// script") {
            script_block(&contents)
        } else {
            None
        };
        let Some(block) = block else {
            continue;
        };
        let toml = script_toml(&block);
        let Some(project) = parse_toml_document_typed(&toml) else {
            let line = block.first().map(|line| line.index + 1).unwrap_or(1) as f64;
            unclassified.push(DetectorUnclassifiedReference {
                component: "script".to_owned(),
                reference: path.to_owned(),
                reason: "the metadata is not TOML".to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        };
        let mut scan = ProjectScan::new(path);
        let wrapped = json!({"project": project});
        scan.declarations = collect_pyproject_runtime(&absolute_path, &toml, &wrapped)?;
        collect_pyproject_dependencies(
            &absolute_path,
            &toml,
            &wrapped,
            &mut scan.dependencies,
            &mut scan.resolved,
        );
        scripts.push(scan);
    }
    scripts.sort_by(|left, right| {
        crate::port::detectors::package_support::locale_cmp(&left.directory, &right.directory)
    });
    Ok(scripts)
}

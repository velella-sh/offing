//! Port of `src/detectors/python/notebooks.ts`.

use crate::port::detectors::package_support::{SourceUsageBoundary, locale_cmp, resolve_path};
use crate::port::detectors::python::parse_notebook::{Notebook, NotebookLine, parse_notebook};
use crate::port::detectors::python::shared::{add_dependency, add_exact_pin};
use crate::port::detectors::python::types::{Declaration, NotebookLocation, ProjectScan};
use crate::port::detectors::read_optional::read_optional;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorUnclassifiedReference, SourceLocation, SourceUsage, SourceUsageContract,
};
use regex::Regex;
use serde_json::json;
use std::sync::LazyLock;

pub const MAXIMUM_NOTEBOOK_BYTES: u64 = 10 * 1024 * 1024;
const MAXIMUM_NOTEBOOKS: usize = 2000;
const MAXIMUM_DEPTH: usize = 16;
static IPYNB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.ipynb$").expect("ipynb"));
static EXACT_CONDA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^==\s*([0-9]+\.[0-9]+(?:\.[0-9]+)?)$").expect("exact conda"));

const SKIPPED: [&str; 18] = [
    ".git",
    ".hg",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    ".venv",
    "build",
    "coverage",
    "dist",
    "node_modules",
    "target",
    "venv",
    ".ipynb_checkpoints",
    "fixtures",
    "__fixtures__",
    "testdata",
    "vendor",
];

pub struct NotebookScan {
    pub project: ProjectScan,
    pub code: Vec<NotebookLine>,
}

fn walk(files: &mut Vec<String>, directory: &str, depth: usize) {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_NOTEBOOKS {
        return;
    }
    let Ok(read) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            file_type.is_dir(),
            file_type.is_file(),
        ));
    }
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    for (name, is_directory, is_file) in entries {
        let path = resolve_path(directory, &[&name]);
        if is_directory && !SKIPPED.contains(&name.as_str()) {
            walk(files, &path, depth + 1);
        } else if is_file && IPYNB.is_match(&name) && files.len() < MAXIMUM_NOTEBOOKS {
            files.push(path);
        }
    }
}

pub fn notebook_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

fn to_scan(path: &str, relative: &str, notebook: &Notebook) -> NotebookScan {
    let mut project = ProjectScan::new(relative);
    for package in &notebook.packages {
        let known = project.dependencies.contains_key(&package.name);
        add_dependency(
            &mut project.dependencies,
            path,
            "",
            &package.name,
            &package.constraint,
            Some(package.source.line),
        );
        if !known && let Some(added) = project.dependencies.get_mut(&package.name) {
            added.notebook = Some(package.source.notebook.clone());
        }
        add_exact_pin(&mut project.resolved, &package.name, &package.constraint);
    }
    for conda in &notebook.conda_python {
        let declaration = if let Some(found) = EXACT_CONDA.captures(&conda.constraint) {
            Declaration {
                path: path.to_owned(),
                line: conda.source.line,
                value: found
                    .get(1)
                    .map(|value| value.as_str().to_owned())
                    .unwrap_or_default(),
                kind: "pinned runtime".to_owned(),
                identity: None,
                notebook: Some(conda.source.notebook.clone()),
            }
        } else {
            Declaration {
                path: path.to_owned(),
                line: conda.source.line,
                value: conda.constraint.clone(),
                kind: "compatibility range".to_owned(),
                identity: None,
                notebook: Some(conda.source.notebook.clone()),
            }
        };
        project.declarations.push(declaration);
    }
    if let Some(kernel) = &notebook.kernel {
        project.declarations.push(Declaration {
            path: path.to_owned(),
            line: kernel.line,
            value: kernel.version.clone(),
            kind: "notebook kernel".to_owned(),
            identity: None,
            notebook: Some(NotebookLocation {
                json_pointer: kernel.json_pointer.clone(),
                cell: None,
                cell_line: None,
            }),
        });
    }
    NotebookScan {
        project,
        code: notebook.code.clone(),
    }
}

pub fn scan_notebooks(
    root: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<NotebookScan>> {
    let mut scans = Vec::new();
    for path in notebook_files(root)? {
        let relative = relative_posix(root, &path)?;
        let mut skip = |reason: &str| {
            unclassified.push(DetectorUnclassifiedReference {
                component: "notebook".to_owned(),
                reference: relative.clone(),
                reason: reason.to_owned(),
                location: SourceLocation {
                    path: relative.clone(),
                    line: Some(1.0),
                    column: None,
                    json_pointer: None,
                },
            });
        };
        let size = std::fs::metadata(&path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if size > MAXIMUM_NOTEBOOK_BYTES {
            skip("the notebook is larger than 10 MiB and was not read");
            continue;
        }
        let Some(contents) = read_optional(&path)? else {
            continue;
        };
        if let Some(notebook) = parse_notebook(&contents) {
            scans.push(to_scan(&path, &relative, &notebook));
        } else {
            skip("the file is not readable as an nbformat 4 notebook");
        }
    }
    Ok(scans)
}

pub fn notebook_usages(
    notebooks: &[NotebookScan],
    contracts: &[SourceUsageContract],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<indexmap::IndexMap<String, Vec<SourceUsage>>> {
    let mut found: indexmap::IndexMap<String, Vec<SourceUsage>> = contracts
        .iter()
        .map(|contract| (contract.id.clone(), Vec::new()))
        .collect();
    if contracts.is_empty() {
        return Ok(found);
    }
    for notebook in notebooks {
        let source = notebook
            .code
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let file = json!({
            "path": notebook.project.directory,
            "language": "python",
            "source": source,
        });
        let Some(result) = boundary.analyze_python_file(&file, contracts)? else {
            continue;
        };
        let Some(map) = result.as_object() else {
            continue;
        };
        for (id, list) in map {
            let Some(items) = list.as_array() else {
                continue;
            };
            for item in items {
                let usage: SourceUsage = serde_json::from_value(item.clone())
                    .map_err(|error| JsError::error(error.to_string()))?;
                let line = usage.location.line.unwrap_or(1.0);
                if !line.is_finite() || line.fract() != 0.0 || line < 1.0 {
                    continue;
                }
                let Some(origin) = notebook.code.get((line as usize) - 1) else {
                    continue;
                };
                let updated = SourceUsage {
                    location: SourceLocation {
                        path: notebook.project.directory.clone(),
                        line: Some(origin.line),
                        column: None,
                        json_pointer: Some(origin.notebook.json_pointer.clone()),
                    },
                    ..usage
                };
                if let Some(target) = found.get_mut(id) {
                    target.push(updated);
                }
            }
        }
    }
    Ok(found)
}

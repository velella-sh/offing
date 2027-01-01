//! Port of `src/detectors/python/project.ts`.

use crate::port::detectors::package_support::resolve_path;
use crate::port::detectors::python::parse_ini::{IniFile, collect_ini_runtime};
use crate::port::detectors::python::parse_lockfiles::collect_lockfiles;
use crate::port::detectors::python::parse_pyproject::{
    collect_pyproject_dependencies, collect_pyproject_runtime,
};
use crate::port::detectors::python::parse_requirements::{
    collect_requirements_file, requirement_files,
};
use crate::port::detectors::python::parse_setup_py::collect_setup_runtime;
use crate::port::detectors::python::parse_version_files::{
    collect_conda_environment, collect_version_files,
};
use crate::port::detectors::python::shared::parse_toml_document_typed;
use crate::port::detectors::python::types::{
    Declaration, Dependencies, ProjectScan, ResolvedVersions,
};
use crate::port::detectors::read_optional::read_optional;
use crate::port::required::CoreResult;
use crate::types::DetectorUnclassifiedReference;
use indexmap::IndexMap;

fn collect_declarations(
    root: &str,
    project_root: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations = collect_version_files(root, project_root, unclassified)?;
    for (name, ini_file) in [
        ("setup.cfg", IniFile::SetupCfg),
        ("tox.ini", IniFile::ToxIni),
    ] {
        let path = resolve_path(project_root, &[name]);
        if let Some(contents) = read_optional(&path)?
            && !contents.is_empty()
        {
            declarations.extend(collect_ini_runtime(&path, &contents, ini_file)?);
        }
    }
    let setup_path = resolve_path(project_root, &["setup.py"]);
    if let Some(contents) = read_optional(&setup_path)?
        && !contents.is_empty()
    {
        declarations.extend(collect_setup_runtime(&setup_path, &contents)?);
    }
    Ok(declarations)
}

pub fn scan_project(
    root: &str,
    directory: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Option<ProjectScan>> {
    let project_root = resolve_path(root, &[directory]);
    let pyproject_path = resolve_path(&project_root, &["pyproject.toml"]);
    let pyproject_contents = read_optional(&pyproject_path)?;
    let has_contents = pyproject_contents
        .as_deref()
        .is_some_and(|text| !text.is_empty());
    let pyproject = if has_contents {
        pyproject_contents
            .as_deref()
            .and_then(parse_toml_document_typed)
    } else {
        None
    };
    let requirements = requirement_files(&project_root)?;
    let version_declarations = collect_declarations(root, &project_root, unclassified)?;
    let mut dependencies: Dependencies = IndexMap::new();
    let mut resolved: ResolvedVersions = IndexMap::new();
    let mut declarations = if let (Some(document), Some(contents)) =
        (&pyproject, &pyproject_contents)
        && has_contents
    {
        collect_pyproject_runtime(&pyproject_path, contents, document)?
    } else {
        Vec::new()
    };
    declarations.extend(version_declarations);
    if let (Some(document), Some(contents)) = (&pyproject, &pyproject_contents)
        && has_contents
    {
        collect_pyproject_dependencies(
            &pyproject_path,
            contents,
            document,
            &mut dependencies,
            &mut resolved,
        );
    }
    for path in &requirements {
        let contents = read_optional(path)?.unwrap_or_default();
        collect_requirements_file(path, &contents, &mut dependencies, &mut resolved);
    }
    declarations.extend(collect_conda_environment(
        root,
        &project_root,
        &mut dependencies,
        &mut resolved,
        unclassified,
    )?);
    if !has_contents
        && requirements.is_empty()
        && declarations.is_empty()
        && dependencies.is_empty()
    {
        return Ok(None);
    }
    collect_lockfiles(&project_root, &mut resolved)?;
    Ok(Some(ProjectScan {
        directory: directory.to_owned(),
        declarations,
        dependencies,
        resolved,
    }))
}

pub fn share_root_lockfile(root: &str, projects: &mut [ProjectScan]) -> CoreResult<()> {
    let mut root_resolved: ResolvedVersions = IndexMap::new();
    collect_lockfiles(root, &mut root_resolved)?;
    for project in projects {
        for (name, versions) in &root_resolved {
            let entry = project.resolved.entry(name.clone()).or_default();
            for version in versions {
                entry.insert(version.clone());
            }
        }
    }
    Ok(())
}

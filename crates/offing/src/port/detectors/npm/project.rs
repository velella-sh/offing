//! Port of `src/detectors/npm/project.ts`.

use crate::port::detectors::npm::lockfiles::index::collect_lock_data;
use crate::port::detectors::npm::lockfiles::shared::{
    DependencyGraph, LockData, ResolvedVersions, empty_lock_data, merge_lock_data,
};
use crate::port::detectors::npm::manifest::parse_package_manifest;
use crate::port::detectors::package_support::resolve_path;
use crate::port::detectors::read_optional::read_optional;
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;
use crate::types::DetectorUnclassifiedReference;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct NpmProject {
    pub directory: String,
    pub manifest_path: String,
    pub contents: String,
    pub manifest: Value,
    pub resolved: ResolvedVersions,
    pub graph: DependencyGraph,
}

pub fn binary_bun_lock_reference(path: &str) -> DetectorUnclassifiedReference {
    DetectorUnclassifiedReference {
        component: "bun.lockb".to_owned(),
        reference: "bun.lockb".to_owned(),
        reason: "the lockfile is binary (bun.lockb), which Offing does not parse; run `bun install` with Bun 1.2+ to generate a text bun.lock file".to_owned(),
        location: crate::types::SourceLocation {
            path: path.to_owned(),
            line: Some(1.0),
            column: None,
            json_pointer: None,
        },
    }
}

pub fn load_npm_project(
    root: &str,
    directory: &str,
    root_manifest: Option<&str>,
    root_lock: &LockData,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Option<NpmProject>> {
    let manifest_path = resolve_path(root, &[directory, "package.json"]);
    let contents = if directory.is_empty() {
        root_manifest.map(str::to_owned)
    } else {
        read_optional(&manifest_path)?
    };
    let Some(contents) = contents.filter(|contents| !contents.is_empty()) else {
        return Ok(None);
    };
    let manifest = match parse_package_manifest(&contents) {
        Ok(manifest) => manifest,
        Err(error) => {
            if directory.is_empty() {
                return Err(error);
            }
            return Ok(None);
        }
    };
    let own = if !directory.is_empty() {
        let own = collect_lock_data(&resolve_path(root, &[directory]))?;
        let lockb_path = resolve_path(root, &[directory, "bun.lockb"]);
        if read_optional(&lockb_path)?.is_some() {
            let relative = relative_posix(root, &lockb_path)?;
            unclassified.push(binary_bun_lock_reference(&relative));
        }
        own
    } else {
        empty_lock_data()
    };
    let merged = merge_lock_data(root_lock, &own);
    Ok(Some(NpmProject {
        directory: directory.to_owned(),
        manifest_path,
        contents,
        manifest,
        resolved: merged.versions,
        graph: merged.graph,
    }))
}

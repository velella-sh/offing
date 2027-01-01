//! Package-local compatibility fact types and repository adapter.
//!
//! `src/compat-check/facts.ts` belongs to the Drift package. This adapter mirrors the
//! version-fact shape and repository reader the Artifacts modules consume so they can be
//! tested against injected facts until the real facts module is wired.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::engine::discover::list_repository_files;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::offing_error::{PortError, PortResult, js_resolve};
use crate::port::package_files::read_bounded_file;
use crate::types::{
    Incompatibility, IncompatibilityDomain, IncompatibilitySource, SourceLocation, StatedVersion,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionFact {
    pub purl: String,
    pub version: String,
    pub location: SourceLocation,
    pub workspace: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepositoryFile {
    pub path: String,
    pub workspace: String,
    pub contents: String,
}

/// A repository snapshot used by the compatibility evaluators.
#[derive(Clone, Debug)]
pub struct Repository {
    pub root: String,
    pub paths: Vec<String>,
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn dirname(path: &str) -> String {
    match path.rfind('/') {
        Some(0) => "/".into(),
        Some(index) => path[..index].to_owned(),
        None => ".".into(),
    }
}

impl Repository {
    /// The text files whose base name passes `wanted`; unreadable and oversized files are skipped.
    pub fn read(&self, wanted: &dyn Fn(&str, &str) -> bool) -> PortResult<Vec<RepositoryFile>> {
        let mut files = Vec::new();
        for path in &self.paths {
            if !wanted(basename(path), path) {
                continue;
            }
            let absolute = js_resolve(&[&self.root, path]);
            let Ok(Some(value)) = read_bounded_file(&absolute) else {
                continue;
            };
            let Some(contents) = value.get("contents").and_then(Value::as_str) else {
                continue;
            };
            files.push(RepositoryFile {
                path: path.clone(),
                workspace: dirname(path),
                contents: contents.to_owned(),
            });
        }
        Ok(files)
    }
}

/// ```typescript
/// openRepository(root: string, ignored: (path: string) => boolean): Promise<Repository>
/// ```
pub fn open_repository(
    root: &str,
    ignored: Option<&dyn Fn(&str) -> bool>,
) -> PortResult<Repository> {
    let paths = list_repository_files(root, &NodeFileSystem, None).map_err(|error| PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    })?;
    let paths = paths
        .into_iter()
        .filter(|path| ignored.is_none_or(|ignored| !ignored(path)))
        .collect();
    Ok(Repository {
        root: root.to_owned(),
        paths,
    })
}

#[derive(Clone, Debug, Default)]
pub struct FactExtra {
    pub line: Option<bool>,
    pub build: Option<String>,
    pub workspace: Option<String>,
}

/// ```typescript
/// fact(file: RepositoryFile, purl: string, version: string, line: number, extra = {}): VersionFact
/// ```
pub fn fact(
    file: &RepositoryFile,
    purl: &str,
    version: &str,
    line: f64,
    extra: FactExtra,
) -> VersionFact {
    VersionFact {
        purl: purl.to_owned(),
        version: version.to_owned(),
        location: SourceLocation {
            path: file.path.clone(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
        workspace: extra.workspace.unwrap_or_else(|| file.workspace.clone()),
        line: extra.line,
        build: extra.build,
    }
}

/// ```typescript
/// versionsOf({ version, line }: VersionFact): string[]
/// ```
pub fn versions_of(fact: &VersionFact) -> Vec<String> {
    if fact.line != Some(true) {
        return vec![fact.version.clone()];
    }
    let parts: Vec<&str> = fact.version.split('.').collect();
    let rest = 3usize.saturating_sub(parts.len());
    ["0", "999"]
        .into_iter()
        .map(|patch| {
            let mut all: Vec<&str> = parts.clone();
            for _ in 0..rest {
                all.push(patch);
            }
            all.join(".")
        })
        .collect()
}

/// ```typescript
/// nearest(subject: VersionFact, candidates: readonly VersionFact[]): VersionFact[]
/// ```
pub fn nearest(subject: &VersionFact, candidates: &[VersionFact]) -> Vec<VersionFact> {
    let mut directory = subject.workspace.clone();
    loop {
        let found: Vec<VersionFact> = candidates
            .iter()
            .filter(|candidate| candidate.workspace == directory)
            .cloned()
            .collect();
        if !found.is_empty() || directory == "." {
            return found;
        }
        directory = match directory.rsplit_once('/') {
            Some((head, _)) if !head.is_empty() => head.to_owned(),
            _ => ".".into(),
        };
    }
}

/// ```typescript
/// incompatibility(domain, subject, requires, constraint, source): Incompatibility
/// ```
pub fn incompatibility(
    domain: IncompatibilityDomain,
    subject: &VersionFact,
    requires: &VersionFact,
    constraint: &str,
    source: &Value,
) -> Incompatibility {
    let side = |fact: &VersionFact| StatedVersion {
        purl: fact.purl.clone(),
        version: fact.version.clone(),
        location: fact.location.clone(),
    };
    let parsed_source: IncompatibilitySource = serde_json::from_value(source.clone())
        .unwrap_or_else(|_| IncompatibilitySource {
            url: source
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            title: source
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        });
    Incompatibility {
        domain,
        subject: side(subject),
        requires: side(requires),
        constraint: constraint.to_owned(),
        source: parsed_source,
    }
}

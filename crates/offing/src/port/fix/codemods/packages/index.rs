//! Port of `src/fix/codemods/packages/index.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use crate::port::detectors::package_support::locale_cmp;
use crate::port::ebb_data::load_data_file;
use crate::port::fix::codemods::packages::ebb_error;
use crate::port::fix::codemods::packages::npm::npm_manifest_edit;
use crate::port::fix::codemods::packages::python::{
    pyproject_manifest_edit, requirements_manifest_edit, script_manifest_edit,
};
use crate::port::fix::codemods::packages::specifiers::{is_specifier_finding, specifier_edit};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, patch_for};
use crate::port::fix::codemods::shared::source::{
    basename, dirname, inside_repository, join_posix, read_repository_file, resolve_posix,
};
use crate::port::plan_touch_set::touch_set;
use crate::port::required::CoreResult;
use crate::port::source_files::source_files;
use crate::types::{Finding, ScanResult};

static DEPENDENCY_NAME: ::std::sync::LazyLock<Regex> = ::std::sync::LazyLock::new(|| {
    Regex::new(r"(?i)^(?:@[a-z0-9._-]+/)?[a-z0-9][a-z0-9._-]*$").unwrap()
});
static REACTIVE_REQUIREMENTS: ::std::sync::LazyLock<Regex> =
    ::std::sync::LazyLock::new(|| Regex::new(r"(?i)^requirements.*\.txt$").unwrap());

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageRename {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub from: String,
    pub to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vers: Option<String>,
}

fn dependency_name(purl: &str, kind: &str) -> CoreResult<Option<String>> {
    let parsed = velella_ebb::purl::parse_purl(purl).map_err(ebb_error)?;
    if parsed.kind != kind
        || parsed.version.is_some()
        || parsed.qualifiers.is_some()
        || parsed.subpath.is_some()
    {
        return Ok(None);
    }
    let name = match &parsed.namespace {
        Some(namespace) if !namespace.is_empty() => format!("{namespace}/{}", parsed.name),
        _ => parsed.name.clone(),
    };
    Ok(DEPENDENCY_NAME.is_match(&name).then_some(name))
}

pub fn standalone_successor(rule: Option<&Value>, kind: &str) -> CoreResult<Option<Candidate>> {
    let Some(rule) = rule else {
        return Ok(None);
    };
    let replacements = rule
        .get("replacements")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let Some((successor, others)) = replacements.split_first() else {
        return Ok(None);
    };
    if successor.get("kind").and_then(Value::as_str) != Some("successor") || !others.is_empty() {
        return Ok(None);
    }
    let Some(rule_purl) = rule.get("purl").and_then(Value::as_str) else {
        return Ok(None);
    };
    let Some(successor_purl) = successor.get("purl").and_then(Value::as_str) else {
        return Ok(None);
    };
    let Some(from) = dependency_name(rule_purl, kind)? else {
        return Ok(None);
    };
    let Some(to) = dependency_name(successor_purl, kind)? else {
        return Ok(None);
    };
    if from == to {
        return Ok(None);
    }
    Ok(Some(Candidate {
        from,
        to,
        vers: successor
            .get("vers")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Npm,
    Pyproject,
    Requirements,
    Script,
    Specifier,
}

fn package_format(finding: &Finding) -> Option<Format> {
    let path = &finding.location.path;
    if is_specifier_finding(finding) {
        return Some(Format::Specifier);
    }
    if path.ends_with(".py") {
        return Some(Format::Script);
    }
    let name = basename(path);
    if name == "package.json" {
        return Some(Format::Npm);
    }
    if name == "pyproject.toml" {
        return Some(Format::Pyproject);
    }
    if REACTIVE_REQUIREMENTS.is_match(&name) {
        return Some(Format::Requirements);
    }
    None
}

fn comparable_path(path: &std::path::Path) -> Option<String> {
    let text = path.to_str()?;
    #[cfg(windows)]
    let text = text.strip_prefix(r"\\?\").unwrap_or(text);
    Some(resolve_posix("", text))
}

/// Reads a dependency manifest that is a regular file, inside the repository, and newline-terminated.
pub fn manifest_source(root: &str, path: &str) -> Result<String, String> {
    let reason = "The dependency manifest is missing or uses a symbolic link.";
    let Some(absolute) = inside_repository(root, path) else {
        return Err(reason.to_owned());
    };
    if path.starts_with('/') || path.contains('\\') || path.split('/').any(|part| part == "..") {
        return Err(reason.to_owned());
    }
    let canonical_root = std::fs::canonicalize(root)
        .ok()
        .and_then(|path| comparable_path(&path));
    let canonical = std::fs::canonicalize(&absolute)
        .ok()
        .and_then(|path| comparable_path(&path));
    let entry = std::fs::symlink_metadata(&absolute).ok();
    let is_file = entry.as_ref().is_some_and(|metadata| metadata.is_file());
    let expected = canonical_root
        .as_deref()
        .map(|root| resolve_posix(root, path));
    if !is_file || expected.is_none() || canonical != expected {
        return Err(reason.to_owned());
    }
    read_repository_file(root, path, "dependency manifest")
}

fn lock_refusal(root: &str, finding: &Finding) -> CoreResult<Option<String>> {
    let mut files: Vec<String> = Vec::new();
    let mut directory = dirname(&finding.location.path);
    loop {
        let absolute = resolve_posix(root, &directory);
        let entries = match std::fs::read_dir(&absolute) {
            Ok(entries) => entries,
            Err(_) => {
                return Ok(Some(
                    "Cannot verify whether a package-manager lockfile exists.".to_owned(),
                ));
            }
        };
        let mut names: Vec<String> = entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            files.push(join_posix(&[&directory, &name]));
        }
        if directory == "." {
            break;
        }
        directory = dirname(&directory);
    }
    let mut cleared = finding.clone();
    cleared.usages = Some(Vec::new());
    let lock: Vec<String> = touch_set(&cleared, &json!({ "files": files }))?
        .into_iter()
        .filter(|path| path != &finding.location.path)
        .collect();
    if lock.is_empty() {
        Ok(None)
    } else {
        Ok(Some(format!(
            "Cannot settle {} offline for the successor package.",
            lock.join(", ")
        )))
    }
}

/// The existing import matcher reports exact package names. A subpath still depends on the old package.
fn subpath_refusal(root: &str, from: &str) -> CoreResult<Option<String>> {
    let prefixes = [
        format!("\"{from}/"),
        format!("'{from}/"),
        format!("`{from}/"),
    ];
    let files = source_files(
        root,
        &json!({"include": ["javascript", "typescript"]}),
        None,
    )?;
    for entry in files {
        let Some(absolute) = entry.get("absolutePath").and_then(Value::as_str) else {
            continue;
        };
        let source = match std::fs::read(absolute) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(_) => {
                return Ok(Some(
                    "Cannot verify the package's source imports.".to_owned(),
                ));
            }
        };
        if prefixes.iter().any(|prefix| source.contains(prefix)) {
            return Ok(Some(
                "The Ebb successor needs a manual migration of the old package's subpath references."
                    .to_owned(),
            ));
        }
    }
    Ok(None)
}

/// The reviewed Python package renames from the v0.1.9 bundled Ebb metadata.
fn reviewed_python() -> IndexMap<String, PackageRename> {
    let mut renames = IndexMap::new();
    for (id, from, to) in [
        (
            "python.package.sklearn.deprecated",
            "sklearn",
            "scikit-learn",
        ),
        (
            "python.package.distribute.deprecated",
            "distribute",
            "setuptools",
        ),
        ("python.package.pep8.deprecated", "pep8", "pycodestyle"),
        ("python.package.imagej.deprecated", "imagej", "pyimagej"),
        (
            "python.package.agentops-toolkit.eol",
            "agentops-toolkit",
            "agentops-accelerator",
        ),
    ] {
        renames.insert(
            id.to_owned(),
            PackageRename {
                from: from.to_owned(),
                to: to.to_owned(),
            },
        );
    }
    renames
}

struct Context<'a> {
    npm: &'a IndexMap<String, PackageRename>,
    skipped_imports: &'a HashSet<String>,
    python: &'a IndexMap<String, PackageRename>,
}

struct EditGroup {
    before: String,
    edits: Vec<Edit>,
    findings: Vec<Finding>,
    changed: bool,
}

fn registry_for(format: Format) -> &'static str {
    if matches!(format, Format::Npm | Format::Specifier) {
        "npm"
    } else {
        "pypi"
    }
}

fn edits_for(
    root: &str,
    finding: &Finding,
    candidate: &Candidate,
    format: Format,
    context: &Context<'_>,
) -> CoreResult<Result<(String, Vec<Edit>), String>> {
    let (from, to) = (&candidate.from, &candidate.to);
    let Some(vers) = &candidate.vers else {
        return Ok(Err(
            "The Ebb rule does not name a successor version range.".to_owned()
        ));
    };
    if finding.dependency_path.is_some() {
        return Ok(Err("The deprecated package is transitive.".to_owned()));
    }
    let reviewed = if registry_for(format) == "npm" {
        context.npm.get(&finding.rule_id)
    } else {
        context.python.get(&finding.rule_id)
    };
    if reviewed.is_none_or(|reviewed| reviewed.from != *from || reviewed.to != *to)
        || context.skipped_imports.contains(&finding.id)
    {
        return Ok(Err(
            "The Ebb successor needs a manual migration before the dependency can be replaced."
                .to_owned(),
        ));
    }
    let path = &finding.location.path;
    let source = match manifest_source(root, path) {
        Ok(text) => text,
        Err(reason) => return Ok(Err(reason)),
    };
    let locked = if format == Format::Script {
        script_lock_refusal(root, path)
    } else {
        lock_refusal(root, finding)?
    };
    if let Some(reason) = locked {
        return Ok(Err(reason));
    }
    let edits = match format {
        Format::Npm => npm_manifest_edit(&source, from, to, vers)?,
        Format::Pyproject => pyproject_manifest_edit(&source, from, to, vers)?,
        Format::Requirements => requirements_manifest_edit(&source, from, to, vers)?,
        Format::Script => script_manifest_edit(&source, from, to, vers)?,
        Format::Specifier => specifier_edit(&source, from, to, vers, path)?,
    };
    let edits = match edits {
        Ok(edits) => edits,
        Err(reason) => return Ok(Err(reason)),
    };
    if format == Format::Npm {
        let directory = resolve_posix(root, &dirname(path));
        if let Some(reason) = subpath_refusal(&directory, from)? {
            return Ok(Err(reason));
        }
    }
    Ok(Ok((source, edits)))
}

fn script_lock_refusal(root: &str, path: &str) -> Option<String> {
    let absolute = resolve_posix(root, &format!("{path}.lock"));
    std::fs::symlink_metadata(absolute)
        .ok()
        .map(|_| format!("Cannot settle {path}.lock offline for the successor package."))
}

fn unique_edits(edits: &[Edit]) -> Vec<Edit> {
    let mut sorted: Vec<Edit> = edits.to_vec();
    sorted.sort_by(|left, right| left.start.cmp(&right.start).then(left.end.cmp(&right.end)));
    let mut unique: Vec<Edit> = Vec::new();
    for edit in sorted {
        let duplicate = unique.last().is_some_and(|previous| {
            previous.start == edit.start
                && previous.end == edit.end
                && previous.replacement == edit.replacement
        });
        if !duplicate {
            unique.push(edit);
        }
    }
    unique
}

/// The manifest patch for one file, refusing changed or overlapping declarations.
pub fn build_manifest_patch(
    path: &str,
    before: &str,
    edits: &[Edit],
    findings: &[Finding],
    changed: bool,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Vec<TrackedPatch> {
    if changed {
        for finding in findings {
            refuse(finding, "The dependency manifest changed during planning.");
        }
        return Vec::new();
    }
    let deduped = unique_edits(edits);
    let overlaps = deduped.iter().enumerate().any(|(index, edit)| {
        deduped
            .get(index.wrapping_sub(1))
            .filter(|_| index > 0)
            .is_some_and(|previous| previous.end > edit.start)
    });
    if overlaps {
        for finding in findings {
            refuse(
                finding,
                "Overlapping successor declarations prevent an unambiguous swap.",
            );
        }
        return Vec::new();
    }
    patch_for(path, before, &deduped, true)
        .into_iter()
        .collect()
}

fn load_rules(path: &str) -> CoreResult<Vec<Value>> {
    Ok(load_data_file(path)?
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn plan_manifest_replacements(
    result: &ScanResult,
    npm_rules: &[Value],
    npm: &IndexMap<String, PackageRename>,
    skipped_imports: &HashSet<String>,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Vec<TrackedPatch>> {
    let has_python = result
        .findings
        .iter()
        .any(|finding| finding.rule_id.starts_with("python.package."));
    let python_rules = if has_python {
        load_rules("registry/python.json")?
    } else {
        Vec::new()
    };
    let python_renames = if has_python {
        reviewed_python()
    } else {
        IndexMap::new()
    };
    let context = Context {
        npm,
        skipped_imports,
        python: &python_renames,
    };
    let mut manifest_edits: IndexMap<String, EditGroup> = IndexMap::new();
    for finding in &result.findings {
        let path = finding.location.path.clone();
        let Some(format) = package_format(finding) else {
            continue;
        };
        let rules = if registry_for(format) == "npm" {
            npm_rules
        } else {
            &python_rules
        };
        let rule = rules
            .iter()
            .find(|rule| rule.get("id").and_then(Value::as_str) == Some(finding.rule_id.as_str()));
        let Some(candidate) = standalone_successor(rule, registry_for(format))? else {
            continue;
        };
        match edits_for(&result.root, finding, &candidate, format, &context)? {
            Err(reason) => refuse(finding, &reason),
            Ok((before, edits)) => {
                let group = manifest_edits.entry(path).or_insert_with(|| EditGroup {
                    before: before.clone(),
                    edits: Vec::new(),
                    findings: Vec::new(),
                    changed: false,
                });
                if group.before != before {
                    group.changed = true;
                }
                group.edits.extend(edits);
                group.findings.push(finding.clone());
            }
        }
    }
    let mut patches = Vec::new();
    for (path, group) in manifest_edits {
        patches.extend(build_manifest_patch(
            &path,
            &group.before,
            &group.edits,
            &group.findings,
            group.changed,
            refuse,
        ));
    }
    Ok(patches)
}

pub fn load_npm_rules() -> CoreResult<Vec<Value>> {
    load_rules("registry/npm.json")
}

pub fn sort_rename_keys(map: &HashMap<String, PackageRename>) -> Vec<(String, PackageRename)> {
    let mut pairs: Vec<_> = map
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    pairs.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    pairs
}

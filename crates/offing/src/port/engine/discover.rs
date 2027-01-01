//! Port of `src/engine/discover.ts`.

use std::collections::BTreeSet;
use std::path::{Component, PathBuf};

use crate::port::collation::locale_compare;
use crate::port::detector_inputs::{declares_input, trim_trailing_slashes};
use crate::port::engine::detect::EngineDetector;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::paths::child_posix_path;
use crate::port::required::{CoreResult, JsError};
use crate::port::usage::support::js_string_cmp;
use crate::types::{DetectorInputs, ScanCoverage, ScanFileSystem};

/// Matches `CLE_FILE_NAME` in cle-ingest without importing that module into the engine.
const CLE_COVERAGE_FILE: &str = "cle.json";

pub const COVERAGE_WALK_LIMIT: f64 = 20_000.0;

/// Vendored and build trees the coverage walk does not enter.
const COVERAGE_SKIPPED_DIRECTORIES: [&str; 17] = [
    ".git",
    ".hg",
    ".venv",
    "venv",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    "coverage",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    "fixtures",
    "__fixtures__",
    "testdata",
];

/// Vendored and build trees repository scan file listing skips.
const SCAN_SKIPPED_DIRECTORIES: [&str; 14] = [
    ".git",
    ".hg",
    ".venv",
    "venv",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    "coverage",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
];

/// True when a repository listing skips this directory name.
pub fn is_skipped_scan_directory(name: &str) -> bool {
    SCAN_SKIPPED_DIRECTORIES.contains(&name)
}

fn io_error_code(error: &std::io::Error) -> Option<&'static str> {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => Some("EACCES"),
        std::io::ErrorKind::NotFound => Some("ENOENT"),
        std::io::ErrorKind::NotADirectory => Some("ENOTDIR"),
        _ => None,
    }
}

fn skipped_read(error: &std::io::Error) -> bool {
    io_error_code(error).is_some()
}

pub(crate) fn resolve_path(path: &str) -> String {
    let normalized = if std::path::MAIN_SEPARATOR == '\\' {
        path.replace('\\', "/")
    } else {
        path.to_owned()
    };
    let absolute = if normalized.starts_with('/') {
        PathBuf::from(normalized)
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let mut base = cwd.to_string_lossy().replace('\\', "/");
        if !normalized.is_empty() {
            if !base.ends_with('/') {
                base.push('/');
            }
            base.push_str(&normalized);
        }
        PathBuf::from(base)
    };
    let mut parts: Vec<String> = Vec::new();
    for component in absolute.components() {
        match component {
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::Prefix(prefix) => {
                parts.push(prefix.as_os_str().to_string_lossy().into_owned());
            }
        }
    }
    format!("/{}", parts.join("/"))
}

pub(crate) fn join_path(left: &str, right: &str) -> String {
    let right = if std::path::MAIN_SEPARATOR == '\\' {
        right.replace('\\', "/")
    } else {
        right.to_owned()
    };
    let left = if std::path::MAIN_SEPARATOR == '\\' {
        left.replace('\\', "/")
    } else {
        left.to_owned()
    };
    if right.starts_with('/') {
        return right;
    }
    if left.is_empty() {
        return right;
    }
    format!("{}/{}", left.trim_end_matches('/'), right)
}

pub(crate) fn relative_path(from: &str, to: &str) -> String {
    let from_resolved = resolve_path(from);
    let to_resolved = resolve_path(to);
    let from_parts: Vec<&str> = from_resolved
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let to_parts: Vec<&str> = to_resolved
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let mut common = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        parts.push("..".to_owned());
    }
    for part in &to_parts[common..] {
        parts.push((*part).to_owned());
    }
    parts.join("/")
}

fn list_coverage_files(
    root: &str,
    walk_limit: f64,
    file_system: &dyn ScanFileSystem,
) -> CoreResult<(Vec<String>, bool)> {
    let mut files = Vec::new();
    let mut visited = 0u64;
    let mut truncated = false;
    let limit = walk_limit as u64;
    walk_coverage(
        root,
        "",
        &mut files,
        &mut visited,
        &mut truncated,
        limit,
        file_system,
    )?;
    Ok((files, truncated))
}

fn walk_coverage(
    directory: &str,
    prefix: &str,
    files: &mut Vec<String>,
    visited: &mut u64,
    truncated: &mut bool,
    limit: u64,
    file_system: &dyn ScanFileSystem,
) -> CoreResult<()> {
    if *visited >= limit {
        *truncated = true;
        return Ok(());
    }
    let entries = match file_system.read_directory(directory) {
        Ok(entries) => entries,
        Err(error) if skipped_read(&error) => return Ok(()),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut entries = entries;
    entries.sort_by(|left, right| js_string_cmp(&left.name, &right.name));
    for entry in entries {
        if *visited >= limit {
            *truncated = true;
            return Ok(());
        }
        *visited += 1;
        if entry.is_directory {
            if !COVERAGE_SKIPPED_DIRECTORIES.contains(&entry.name.as_str()) {
                let child = join_path(directory, &entry.name);
                let child_prefix = child_posix_path(prefix, &entry.name)?;
                walk_coverage(
                    &child,
                    &child_prefix,
                    files,
                    visited,
                    truncated,
                    limit,
                    file_system,
                )?;
            }
            continue;
        }
        if entry.is_file {
            let child_prefix = child_posix_path(prefix, &entry.name)?;
            files.push(child_prefix);
        }
    }
    Ok(())
}

/// Repository-relative paths under `root`, skipping build and vendor directories.
pub fn list_repository_files(
    root: &str,
    file_system: &dyn ScanFileSystem,
    excluded_directory: Option<&str>,
) -> CoreResult<Vec<String>> {
    let physical = |path: &str| {
        file_system
            .real_path(path)
            .unwrap_or_else(|_| path.to_owned())
    };
    let excluded = excluded_directory.map(|excluded| {
        let physical_root = physical(root);
        let physical_excluded = physical(excluded);
        resolve_path(&format!(
            "{}/{}",
            resolve_path(root),
            relative_path(&physical_root, &physical_excluded)
        ))
    });
    let mut files = Vec::new();
    walk_repository(
        &resolve_path(root),
        "",
        excluded.as_deref(),
        &mut files,
        file_system,
    )?;
    Ok(files)
}

fn walk_repository(
    directory: &str,
    prefix: &str,
    excluded: Option<&str>,
    files: &mut Vec<String>,
    file_system: &dyn ScanFileSystem,
) -> CoreResult<()> {
    let entries = match file_system.read_directory(directory) {
        Ok(entries) => entries,
        Err(error) if skipped_read(&error) => return Ok(()),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut entries = entries;
    entries.sort_by(|left, right| js_string_cmp(&left.name, &right.name));
    for entry in entries {
        if entry.is_directory {
            let path = join_path(directory, &entry.name);
            if excluded != Some(path.as_str())
                && !SCAN_SKIPPED_DIRECTORIES.contains(&entry.name.as_str())
            {
                let child_prefix = child_posix_path(prefix, &entry.name)?;
                walk_repository(&path, &child_prefix, excluded, files, file_system)?;
            }
            continue;
        }
        if entry.is_file {
            files.push(child_posix_path(prefix, &entry.name)?);
        }
    }
    Ok(())
}

fn coverage_inputs(detector: &dyn EngineDetector) -> Option<DetectorInputs> {
    let inputs = detector.inputs()?;
    if detector.id() == "cle" {
        return Some(DetectorInputs {
            file_names: Some(vec![CLE_COVERAGE_FILE.to_owned()]),
            extensions: None,
            directories: Some(vec!["node_modules".to_owned()]),
            source_extensions: None,
        });
    }
    Some(DetectorInputs {
        file_names: inputs.file_names.clone(),
        extensions: inputs.extensions.clone(),
        directories: inputs.directories.clone(),
        source_extensions: None,
    })
}

fn matched_via_file_name_or_directory(inputs: &DetectorInputs, path: &str) -> CoreResult<bool> {
    let narrowed = DetectorInputs {
        file_names: inputs.file_names.clone(),
        extensions: None,
        directories: inputs.directories.clone(),
        source_extensions: None,
    };
    declares_input(&narrowed, path)
}

/// Which detectors matched files on disk, which of those files they declare, and which
/// unclassified paths were seen.
pub fn build_scan_coverage(
    root: &str,
    detectors: &[&dyn EngineDetector],
    unsupported_files: &[String],
    walk_limit: Option<f64>,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<ScanCoverage> {
    let with_inputs: Vec<(&dyn EngineDetector, DetectorInputs)> = detectors
        .iter()
        .filter_map(|detector| coverage_inputs(*detector).map(|inputs| (*detector, inputs)))
        .collect();
    let sort_unsupported = |values: &[String]| {
        let mut sorted = values.to_vec();
        sorted.sort_by(|left, right| locale_compare(left, right));
        sorted
    };
    if with_inputs.is_empty() {
        return Ok(ScanCoverage {
            ecosystems: Vec::new(),
            files_read: Vec::new(),
            unsupported_files: sort_unsupported(unsupported_files),
            truncated: None,
        });
    }
    let directory_prefixes: Vec<String> = with_inputs
        .iter()
        .flat_map(|(_, inputs)| {
            inputs
                .directories
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(|directory| format!("{}/", trim_trailing_slashes(&directory)))
        })
        .collect();
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let (files, truncated) =
        list_coverage_files(root, walk_limit.unwrap_or(COVERAGE_WALK_LIMIT), file_system)?;
    let mut ecosystems = Vec::new();
    let mut files_read = BTreeSet::new();
    for (detector, inputs) in &with_inputs {
        let matched: Vec<&String> = files
            .iter()
            .filter(|path| {
                if !declares_input(inputs, path).unwrap_or(false) {
                    return false;
                }
                if matched_via_file_name_or_directory(inputs, path).unwrap_or(false) {
                    return true;
                }
                !directory_prefixes.iter().any(|prefix| {
                    path.as_str() == prefix.strip_suffix('/').unwrap_or(prefix)
                        || path.starts_with(prefix)
                })
            })
            .collect();
        if matched.is_empty() {
            continue;
        }
        ecosystems.push(detector.id().to_owned());
        for path in matched {
            files_read.insert(path.clone());
        }
    }
    ecosystems.sort_by(|left, right| locale_compare(left, right));
    let mut files_read: Vec<String> = files_read.into_iter().collect();
    files_read.sort_by(|left, right| locale_compare(left, right));
    let mut unsupported: Vec<String> = unsupported_files.to_vec();
    unsupported.sort_by(|left, right| locale_compare(left, right));
    unsupported.dedup();
    Ok(ScanCoverage {
        ecosystems,
        files_read,
        unsupported_files: unsupported,
        truncated: truncated.then_some(true),
    })
}

/// The immediate subdirectories of `directory` that are Git repositories, sorted by name.
pub fn find_repositories(
    directory: &str,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<Vec<String>> {
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let root = resolve_path(directory);
    let entries = file_system
        .read_directory(&root)
        .map_err(|error| JsError::error(error.to_string()))?;
    let mut repositories = Vec::new();
    for entry in entries {
        if !entry.is_directory {
            continue;
        }
        let candidate = join_path(&root, &entry.name);
        if file_system
            .exists(&join_path(&candidate, ".git"))
            .unwrap_or(false)
        {
            repositories.push(candidate);
        }
    }
    repositories.sort_by(|left, right| locale_compare(left, right));
    Ok(repositories)
}

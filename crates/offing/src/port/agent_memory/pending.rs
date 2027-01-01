//! Port of `src/agent-memory/pending.ts`.

use crate::port::offing_error::{PortResult, js_resolve};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::events::digest;
use super::store::{
    StoreOptions, create_dir_0700, memory_directory, retention_ms, write_file_0600,
};

/// The files one hook run scanned after an edit, and everything the scan found, at any severity.
#[derive(Clone, Debug, Default)]
pub struct HookScan {
    pub files: Vec<String>,
    pub findings: Vec<Value>,
}

impl HookScan {
    pub fn from_value(value: &Value) -> Self {
        let files = value
            .get("files")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let findings = value
            .get("findings")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Self { files, findings }
    }
}

fn finding_rule_id(finding: &Value) -> Option<&str> {
    finding.get("ruleId").and_then(Value::as_str)
}

fn finding_path(finding: &Value) -> Option<&str> {
    finding
        .get("location")
        .and_then(|location| location.get("path"))
        .and_then(Value::as_str)
}

fn mtime_ms(path: &Path) -> Option<f64> {
    let modified: SystemTime = fs::metadata(path).ok()?.modified().ok()?;
    Some(match modified.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs_f64() * 1000.0,
        Err(before) => -(before.duration().as_secs_f64() * 1000.0),
    })
}

fn read_dir_names(directory: &Path) -> PortResult<Vec<String>> {
    let entries = fs::read_dir(directory).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "scandir", &directory.to_string_lossy())
    })?;
    Ok(entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect())
}

fn remove_force(path: &Path) {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            let _ = fs::remove_dir_all(path);
        }
        _ => {
            let _ = fs::remove_file(path);
        }
    }
}

/**
 * Keeps one empty-handed marker per (session, file, rule) still rejected, named by digests only, and returns the
 * rules whose last rejected file in this session was just scanned without them. One file per marker, so
 * concurrent hooks never overwrite one another.
 */
pub fn settle_rejections(
    root: &str,
    session_id: &str,
    rejected: &[Value],
    scan: Option<&HookScan>,
    options: &StoreOptions,
) -> PortResult<Vec<String>> {
    let env = options.env_or_process();
    let directory = Path::new(&memory_directory(root, Some(&env))?).join("pending");
    create_dir_0700(&directory).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "mkdir", &directory.to_string_lossy())
    })?;
    let session = digest(&[session_id]);
    let file_key =
        |file: &str| -> String { format!("{}.{}", session, digest(&[js_resolve(&[root, file])])) };

    let oldest = options.now_ms() as f64 - retention_ms(Some(&env));
    for name in read_dir_names(&directory)? {
        let file = directory.join(&name);
        if let Some(modified) = mtime_ms(&file)
            && modified < oldest
        {
            remove_force(&file);
        }
    }

    for finding in rejected {
        let (Some(rule_id), Some(path)) = (finding_rule_id(finding), finding_path(finding)) else {
            continue;
        };
        let marker = directory.join(format!("{}.{}", file_key(path), digest(&[rule_id])));
        write_file_0600(&marker, rule_id.as_bytes()).map_err(|error| {
            crate::port::offing_error::node_fs_error(&error, "open", &marker.to_string_lossy())
        })?;
    }

    let mut cleared: BTreeSet<String> = BTreeSet::new();
    let names = read_dir_names(&directory)?;
    // shortcut: a file the detectors cannot parse reports nothing and reads as clean; needs parse errors from scans.
    let scanned_files: &[String] = scan.map(|scan| scan.files.as_slice()).unwrap_or(&[]);
    for path in scanned_files {
        let prefix = format!("{}.", file_key(path));
        let present: BTreeSet<String> = scan
            .map(|scan| scan.findings.as_slice())
            .unwrap_or(&[])
            .iter()
            .filter(|finding| finding_path(finding) == Some(path.as_str()))
            .filter_map(finding_rule_id)
            .map(|rule_id| digest(&[rule_id]))
            .collect();
        for name in names.iter().filter(|name| name.starts_with(&prefix)) {
            let rule_digest = name.get(name.len().saturating_sub(64)..).unwrap_or("");
            if present.contains(rule_digest) {
                continue;
            }
            let marker = directory.join(name);
            let rule_id = fs::read(&marker)
                .ok()
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
            remove_force(&marker);
            if let Some(rule_id) = rule_id {
                cleared.insert(rule_id);
            }
        }
    }

    let left = read_dir_names(&directory)?
        .into_iter()
        .filter(|name| name.starts_with(&format!("{session}.")))
        .collect::<Vec<_>>();
    let mut result: Vec<String> = cleared
        .into_iter()
        .filter(|rule_id| {
            let suffix = format!(".{}", digest(&[rule_id]));
            !left.iter().any(|name| name.ends_with(&suffix))
        })
        .collect();
    result.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(result)
}

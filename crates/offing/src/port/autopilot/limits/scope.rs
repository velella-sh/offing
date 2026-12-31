//! Port of `src/autopilot/limits/scope.ts`.

use crate::port::autopilot::limits::config::is_autopilot_path;
use crate::types::FilePatch;
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::OnceLock;

fn lockfile_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?:^bun\.lockb$|^go(?:\.work)?\.sum$|^npm-shrinkwrap\.json$|(?:\.|-)lock(?:\.json|\.ya?ml|\.hcl)?$|\.lockfile$)",
        )
        .unwrap()
    })
}

fn git_temp_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^\.?git~[0-9]+$").unwrap())
}

fn key_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?:^id_(?:rsa|dsa|ecdsa|ed25519)(?:_sk)?$|\.(?:pem|key|ppk|p12|pfx|keystore|jks)$)",
        )
        .unwrap()
    })
}

fn trailing_dot_space_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"[ .]+$").unwrap())
}

fn dot_slash_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"[ .](?:/|$)").unwrap())
}

pub fn canonical(path: &str) -> String {
    path.to_lowercase()
        .split('/')
        .map(|part| trailing_dot_space_pattern().replace(part, "").into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn protected_path(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts.last().copied().unwrap_or("");
    path == ".github/workflows"
        || path.starts_with(".github/workflows/")
        || parts.iter().any(|part| {
            part.starts_with(".env") || *part == ".git" || git_temp_pattern().is_match(part)
        })
        || key_pattern().is_match(name)
        || name == ".offing.json"
        || lockfile_pattern().is_match(name)
}

#[derive(Clone, Debug)]
pub struct PathScope {
    allowed: BTreeSet<String>,
    denied: BTreeSet<String>,
}

impl PathScope {
    pub fn permits(&self, path: &str) -> bool {
        if !self.allowed.contains(path)
            || !is_autopilot_path(path)
            || dot_slash_pattern().is_match(path)
        {
            return false;
        }
        let candidate = canonical(path);
        !self.denied.contains(&candidate) && !protected_path(&candidate)
    }
}

pub fn create_path_scope(config: &Value, packets: &[Value], test_files: &[String]) -> PathScope {
    let mut allowed = BTreeSet::new();
    match config.get("allowedPaths") {
        Some(Value::Array(values)) => {
            for value in values {
                if let Some(path) = value.as_str() {
                    allowed.insert(path.to_string());
                }
            }
        }
        Some(Value::Null) | None => {
            for packet in packets {
                if let Some(files) = packet.get("affectedFiles").and_then(Value::as_array) {
                    for file in files {
                        if let Some(path) = file.as_str() {
                            allowed.insert(path.to_string());
                        }
                    }
                }
            }
            for file in test_files {
                allowed.insert(file.clone());
            }
        }
        Some(_) => {}
    }
    let denied = config
        .get("deniedPaths")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(canonical)
                .collect()
        })
        .unwrap_or_default();
    PathScope { allowed, denied }
}

/// Codemods are allowed only when every patch stays within scope and is free of secrets.
pub fn permits_codemod_patches<P, S>(patches: &[FilePatch], permits: P, contains_secret: S) -> bool
where
    P: Fn(&str) -> bool,
    S: Fn(&str) -> bool,
{
    patches.iter().all(|patch| {
        permits(&patch.path) && !contains_secret(&patch.path) && !contains_secret(&patch.diff)
    })
}

//! Port of `src/detectors/nix-bazel.ts`.

use serde_json::Value;

use crate::port::detectors::kubernetes::index::repo_fs;
use crate::port::detectors::nix_bazel::parse::{
    NixBazelDeclaration, parse_bazel_version, parse_flake_lock, parse_module_bazel,
};
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::required::CoreResult;
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::types::{DetectorContext, DetectorFinding, DetectorInputs};
use velella_ebb::purl::purl_identity;

pub mod parse;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "fixtures",
    "testdata",
];
const FLAKE_LOCK: &str = "flake.lock";
const BAZEL_VERSION: &str = ".bazelversion";
const MODULE_BAZEL: &str = "MODULE.bazel";

/// Whether a file name is a Nix/Bazel declaration file.
pub fn is_declaration_file(name: &str) -> bool {
    matches!(name, FLAKE_LOCK | BAZEL_VERSION | MODULE_BAZEL)
}

/// Declaration files in walk order.
pub fn declaration_files(root: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    fn walk(directory: &str, depth: usize, files: &mut Vec<(String, String)>) {
        if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
            return;
        }
        for entry in repo_fs::read_entries(directory) {
            if entry.is_directory && !SKIPPED_DIRECTORIES.contains(&entry.name.as_str()) {
                walk(&entry.path, depth + 1, files);
            } else if entry.is_file && is_declaration_file(&entry.name) {
                files.push((entry.path, entry.name));
            }
        }
    }
    walk(root, 0, &mut files);
    files
}

fn contains(rule: &Value, version: &str) -> bool {
    rule_covers(rule, version).unwrap_or(false)
}

fn parse_declarations(name: &str, contents: &str) -> Vec<NixBazelDeclaration> {
    match name {
        FLAKE_LOCK => parse_flake_lock(contents),
        BAZEL_VERSION => parse_bazel_version(contents),
        MODULE_BAZEL => parse_module_bazel(contents),
        _ => Vec::new(),
    }
}

fn declares_text(name: &str, value: &str) -> String {
    match name {
        FLAKE_LOCK => format!("pins the nixpkgs {value} channel"),
        BAZEL_VERSION => format!("selects Bazel {value}"),
        MODULE_BAZEL => {
            let major = value.split('.').next().unwrap_or(value);
            format!("allows no Bazel newer than major {major}")
        }
        _ => String::new(),
    }
}

fn purl_for(name: &str) -> &'static str {
    match name {
        FLAKE_LOCK => "pkg:generic/nixos",
        _ => "pkg:github/bazelbuild/bazel",
    }
}

/// Scan a repository with an injected rule set.
pub fn nix_bazel_scan_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let files = declaration_files(&context.root);
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let filtered: Vec<Value> = rules
        .iter()
        .filter(|rule| is_component_impact_rule(rule).unwrap_or(false))
        .cloned()
        .collect();
    let mut findings = Vec::new();
    for (file, name) in files {
        let contents = repo_fs::read_text(&file).unwrap_or_default();
        let path = crate::port::paths::relative_posix(&context.root, &file)?;
        let purl = purl_for(&name);
        let target_identity = purl_identity(purl).unwrap_or_else(|_| purl.to_owned());
        for declaration in parse_declarations(&name, &contents) {
            let rule = filtered.iter().find(|rule| {
                rule.get("purl")
                    .and_then(Value::as_str)
                    .and_then(|purl| purl_identity(purl).ok())
                    .as_deref()
                    == Some(target_identity.as_str())
                    && contains(rule, &declaration.value)
            });
            if let Some(rule) = rule {
                let summary = format!(
                    "{path} {}. {}",
                    declares_text(&name, &declaration.value),
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                findings.push(rule_finding(
                    rule,
                    &path,
                    declaration.line as f64,
                    &summary,
                )?);
            }
        }
    }
    sort_findings(&mut findings)?;
    Ok(findings)
}

/// Scan a repository with the active bundled registry.
pub fn nix_bazel_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    let registry = load_data_file("registry/infrastructure.json")?;
    let rules = registry
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    nix_bazel_scan_with_rules(context, &rules)
}

/// Scan a repository.
pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    nix_bazel_scan(context)
}

#[derive(Clone, Copy, Debug)]
pub struct NixBazelDetector;

impl NixBazelDetector {
    pub const ID: &'static str = "nix-bazel";

    pub fn inputs() -> DetectorInputs {
        DetectorInputs {
            file_names: Some(vec![
                FLAKE_LOCK.into(),
                BAZEL_VERSION.into(),
                MODULE_BAZEL.into(),
            ]),
            extensions: None,
            directories: None,
            source_extensions: None,
        }
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        nix_bazel_scan(context)
    }
}

pub fn nix_bazel_detector() -> NixBazelDetector {
    NixBazelDetector
}

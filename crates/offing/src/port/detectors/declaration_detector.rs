//! Port of `src/detectors/declaration-detector.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::read_optional::read_optional;
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::types::{DetectorContext, DetectorFinding};
use serde_json::Value;
use std::path::Path;

pub const INFRASTRUCTURE: &str = "registry/infrastructure.json";
const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const SKIPPED_DIRECTORIES: [&str; 7] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "fixtures",
    "testdata",
];

pub struct DeclarationKind {
    pub name: &'static str,
    pub purl: &'static str,
    pub registry: Option<&'static str>,
    pub parse: fn(&str) -> CoreResult<Vec<Value>>,
    pub judge: fn(&[Value], &str) -> CoreResult<Option<Value>>,
    pub declares: fn(&str) -> String,
}

pub fn matches(pattern: &str, name: &str) -> bool {
    match pattern.strip_prefix('*') {
        Some(suffix) => name.ends_with(suffix),
        None => name == pattern,
    }
}

pub fn registry_rules(path: &str) -> CoreResult<Vec<Value>> {
    let data = load_data_file(path)?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

struct FoundFile {
    file: String,
    kind: usize,
}

fn walk(
    directory: &Path,
    depth: usize,
    kinds: &[DeclarationKind],
    files: &mut Vec<FoundFile>,
) -> CoreResult<()> {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
        return Ok(());
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Ok(());
    };
    let mut entries: Vec<(String, std::path::PathBuf, std::fs::FileType)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let file_type = entry.file_type().ok()?;
            Some((name, entry.path(), file_type))
        })
        .collect();
    entries.sort_by(|left, right| locale_compare(&left.0, &right.0));
    for (name, path, file_type) in entries {
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(&path, depth + 1, kinds, files)?;
            }
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        if let Some(index) = kinds.iter().position(|kind| matches(kind.name, &name)) {
            files.push(FoundFile {
                file: path.to_string_lossy().into_owned(),
                kind: index,
            });
        }
    }
    Ok(())
}

pub fn declaration_files(
    root: &str,
    kinds: &[DeclarationKind],
) -> CoreResult<Vec<(String, usize)>> {
    let mut found = Vec::new();
    walk(Path::new(root), 0, kinds, &mut found)?;
    Ok(found
        .into_iter()
        .map(|entry| (entry.file, entry.kind))
        .collect())
}

pub fn scan_kinds(
    context: &DetectorContext,
    kinds: &[DeclarationKind],
) -> CoreResult<Vec<DetectorFinding>> {
    let files = declaration_files(&context.root, kinds)?;
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let mut registries: Vec<&str> = Vec::new();
    for (_, index) in &files {
        let registry = kinds[*index].registry.unwrap_or(INFRASTRUCTURE);
        if !registries.contains(&registry) {
            registries.push(registry);
        }
    }
    let mut rules = Vec::new();
    for registry in registries {
        for rule in registry_rules(registry)? {
            if is_component_impact_rule(&rule)? {
                rules.push(rule);
            }
        }
    }
    let identities: Vec<String> = kinds
        .iter()
        .map(|kind| {
            velella_ebb::purl::purl_identity(kind.purl)
                .map_err(|error| JsError::error(error.message))
        })
        .collect::<Result<_, _>>()?;
    let mut findings = Vec::new();
    for (file, index) in &files {
        let kind = &kinds[*index];
        let Some(contents) = read_optional(file)? else {
            continue;
        };
        let path = relative_posix(&context.root, file)?;
        let applicable: Vec<Value> = rules
            .iter()
            .filter(|rule| {
                rule.get("purl")
                    .and_then(Value::as_str)
                    .and_then(|purl| velella_ebb::purl::purl_identity(purl).ok())
                    .is_some_and(|identity| identity == identities[*index])
            })
            .cloned()
            .collect();
        for declaration in (kind.parse)(&contents)? {
            let Some(value) = declaration.get("value").and_then(Value::as_str) else {
                continue;
            };
            let Some(line) = declaration.get("line").and_then(Value::as_f64) else {
                continue;
            };
            if let Some(rule) = (kind.judge)(&applicable, value)? {
                let summary = format!(
                    "{path} {}. {}",
                    (kind.declares)(value),
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                findings.push(rule_finding(&rule, &path, line, &summary)?);
            }
        }
    }
    sort_findings(&mut findings)?;
    Ok(findings)
}

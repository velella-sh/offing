//! Port of `src/detectors/deno/index.ts`.

use crate::port::detectors::deno::parse::{
    exact_version_pin, parse_bun_version, parse_bunfig, parse_deno_json,
};
use crate::port::detectors::deno::parse_tool_versions::parse_tool_versions;
use crate::port::detectors::package_support::{
    locale_cmp, mise_declarations_with, number_value, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::port::version_files::mise::{MISE_FILE_NAMES, MISE_FILES};
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 12] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    ".dart_tool",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const DENO_PURL: &str = "pkg:generic/deno";
const BUN_PURL: &str = "pkg:generic/bun";
static EXACT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("exact version")
});

fn wanted_name(name: &str) -> bool {
    matches!(
        name,
        "deno.json" | "deno.jsonc" | "bunfig.toml" | ".bun-version" | ".tool-versions"
    ) || MISE_FILE_NAMES.contains(name)
}

fn walk(files: &mut Vec<String>, directory: &str, depth: usize) {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
        return;
    }
    let Ok(read) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<(String, bool, bool)> = Vec::new();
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
        if is_directory {
            if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file && wanted_name(&name) {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn deno_bun_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

pub fn rules_by_purl(rules: &[Value]) -> CoreResult<HashMap<String, Vec<Value>>> {
    let mut grouped: HashMap<String, Vec<Value>> = HashMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(key) = velella_ebb::purl::purl_identity(purl) else {
            continue;
        };
        grouped.entry(key).or_default().push(rule.clone());
    }
    Ok(grouped)
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> CoreResult<Option<Value>> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Ok(Some(rule.clone())),
            _ => continue,
        }
    }
    Ok(None)
}

pub fn declarations_for(name: &str, contents: &str) -> CoreResult<Vec<Value>> {
    match name {
        ".bun-version" => parse_bun_version(contents),
        ".tool-versions" => parse_tool_versions(contents),
        "bunfig.toml" => parse_bunfig(contents),
        _ => parse_deno_json(contents),
    }
}

fn mise_declarations(
    path: &str,
    contents: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>> {
    mise_declarations_with(
        path,
        contents,
        |purl, value, line| {
            let kind = match purl {
                DENO_PURL => "deno-runtime",
                BUN_PURL => "bun-runtime",
                _ => return None,
            };
            Some(match exact_version_pin(value) {
                Ok(Some(version)) => vec![serde_json::json!({
                    "kind": kind,
                    "value": version,
                    "line": number_value(line),
                })],
                _ => Vec::new(),
            })
        },
        unclassified,
    )
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/deno.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_with_rules_observed(context, rules, &mut |_| {})
}

pub fn analyze_with_rules_observed(
    context: &DetectorContext,
    rules: &[Value],
    on_read: &mut dyn FnMut(&str),
) -> CoreResult<DetectorAnalysis> {
    let files = deno_bun_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = rules_by_purl(rules)?;
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    for file in files {
        let path = relative_posix(&context.root, &file)?;
        on_read(&path);
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let declarations = if MISE_FILE_NAMES.contains(name.as_str()) {
            mise_declarations(&path, &contents, &mut unclassified)?
        } else {
            declarations_for(&name, &contents)?
        };
        for declaration in declarations {
            let value = declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("");
            if !EXACT_VERSION.is_match(value) {
                continue;
            }
            let kind = declaration
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("");
            let (purl, runtime) = if kind == "deno-runtime" {
                (DENO_PURL, "Deno")
            } else {
                (BUN_PURL, "Bun")
            };
            let line = declaration
                .get("line")
                .and_then(Value::as_f64)
                .unwrap_or(1.0);
            let candidates = by_purl.get(purl).map(Vec::as_slice).unwrap_or(&[]);
            if let Some(rule) = first_matching_rule(candidates, value)? {
                let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                findings.push(rule_finding(
                    &rule,
                    &path,
                    line,
                    &format!("{path} pins {runtime} {value}. {summary}"),
                )?);
            }
        }
    }
    sort_findings(&mut findings)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn deno_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(deno_detector_analyze(context)?.findings)
}

pub fn deno_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules)
}

pub fn deno_detector_inputs() -> Value {
    let mut files = vec![
        "deno.json",
        "deno.jsonc",
        "bunfig.toml",
        ".bun-version",
        ".tool-versions",
    ];
    files.extend(MISE_FILES);
    serde_json::json!({"fileNames": files})
}

pub fn deno_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(serde_json::json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "deno",
        "inputs": deno_detector_inputs(),
    }))
}

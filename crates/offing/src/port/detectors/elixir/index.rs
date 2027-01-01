//! Port of `src/detectors/elixir/index.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::elixir::parse_elixir_runtime::{
    elixir_declarations, erlang_declarations, parse_tool_versions,
};
use crate::port::detectors::elixir::parse_mix_exs::parse_mix_exs;
use crate::port::detectors::elixir::parse_mix_lock::parse_mix_lock;
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::port::version_files::mise::{MISE_FILE_NAMES, no_version_data, parse_mise_pins};
use crate::types::{DetectorAnalysis, DetectorContext, DetectorFinding};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 14] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    "deps",
    "_build",
    ".elixir_ls",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const ELIXIR_PURL: &str = "pkg:generic/elixir";
const ERLANG_PURL: &str = "pkg:generic/erlang";
const HEX_PURL_PREFIX: &str = "pkg:hex/";
const ELIXIR_FILES: [&str; 5] = [
    ".tool-versions",
    "mise.toml",
    ".mise.toml",
    "mix.exs",
    "mix.lock",
];
static EXACT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9][0-9]*(?:\.[0-9]+)?(?:\.[0-9]+)?$").expect("exact version")
});

fn elixir_files(root: &str) -> Vec<String> {
    fn walk(directory: &Path, depth: usize, files: &mut Vec<String>) {
        if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
            return;
        }
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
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
                    walk(&path, depth + 1, files);
                }
            } else if file_type.is_file() && ELIXIR_FILES.contains(&name.as_str()) {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    let mut files = Vec::new();
    walk(Path::new(root), 0, &mut files);
    files
}

pub fn elixir_files_typed(root: &str) -> Vec<String> {
    elixir_files(root)
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> Option<Value> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Some(rule.clone()),
            _ => continue,
        }
    }
    None
}

pub fn covers_every_version(rule: &Value) -> bool {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    velella_ebb::vers::parse_vers_lenient(vers).is_ok_and(|parsed| parsed.all)
}

pub fn rule_for_declared(rules: &[Value], value: &str) -> Option<Value> {
    if EXACT_VERSION.is_match(value) {
        first_matching_rule(rules, value)
    } else {
        rules
            .iter()
            .find(|rule| covers_every_version(rule))
            .cloned()
    }
}

fn percent_decode(value: &str) -> CoreResult<String> {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(JsError::new("URIError", "URI malformed"));
            }
            let high = bytes[index + 1];
            let low = bytes[index + 2];
            if !high.is_ascii_hexdigit() || !low.is_ascii_hexdigit() {
                return Err(JsError::new("URIError", "URI malformed"));
            }
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                _ => 0,
            };
            output.push(digit(high) * 16 + digit(low));
            index += 3;
        } else {
            output.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(output).map_err(|_| JsError::new("URIError", "URI malformed"))
}

pub fn hex_package_rules(rules: &[Value]) -> CoreResult<IndexMap<String, Vec<Value>>> {
    let mut package_rules: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let Some(rest) = purl.strip_prefix(HEX_PURL_PREFIX) else {
            continue;
        };
        let name = percent_decode(rest)?;
        package_rules.entry(name).or_default().push(rule.clone());
    }
    Ok(package_rules)
}

fn read_utf8(file: &str) -> Option<String> {
    std::fs::read(file)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn judge_runtime_declarations(
    path: &str,
    declarations: &[Value],
    elixir_rules: &[Value],
    erlang_rules: &[Value],
    report: &mut dyn FnMut(&Value, &str, f64, &str) -> CoreResult<()>,
) -> CoreResult<()> {
    for declaration in declarations {
        let kind = declaration
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if kind == "elixir" {
            if let Some(rule) = first_matching_rule(elixir_rules, value) {
                let summary = format!(
                    "{path} pins Elixir {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                report(&rule, path, line, &summary)?;
            }
        } else if let Some(rule) = first_matching_rule(erlang_rules, value) {
            let summary = format!(
                "{path} pins Erlang/OTP {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            report(&rule, path, line, &summary)?;
        }
    }
    Ok(())
}

fn judge_mix_exs(
    path: &str,
    contents: &str,
    elixir_rules: &[Value],
    package_rules: &IndexMap<String, Vec<Value>>,
    report: &mut dyn FnMut(&Value, &str, f64, &str) -> CoreResult<()>,
) -> CoreResult<()> {
    for declaration in parse_mix_exs(contents)? {
        let kind = declaration
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if kind == "elixir" {
            if let Some(rule) = rule_for_declared(elixir_rules, value) {
                let summary = format!(
                    "{path} declares Elixir {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                report(&rule, path, line, &summary)?;
            }
            continue;
        }
        let name = declaration
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("");
        for rule in package_rules.get(name).into_iter().flatten() {
            if covers_every_version(rule) {
                let summary = format!(
                    "{path} depends on {name} {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                report(rule, path, line, &summary)?;
            }
        }
    }
    Ok(())
}

fn judge_mix_lock(
    path: &str,
    contents: &str,
    package_rules: &IndexMap<String, Vec<Value>>,
    report: &mut dyn FnMut(&Value, &str, f64, &str) -> CoreResult<()>,
) -> CoreResult<()> {
    for declaration in parse_mix_lock(contents)? {
        let name = declaration
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let rules = package_rules.get(name).cloned().unwrap_or_default();
        if let Some(rule) = first_matching_rule(&rules, value) {
            let summary = format!(
                "{path} resolves {name} {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            report(&rule, path, line, &summary)?;
        }
    }
    Ok(())
}

fn mise_elixir_declarations(
    path: &str,
    contents: &str,
    unclassified: &mut Vec<crate::types::DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>> {
    let mut declarations = Vec::new();
    for pin in parse_mise_pins(contents)? {
        let purl = pin.get("purl").and_then(Value::as_str).unwrap_or("");
        let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
        let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let parsed = match purl {
            ELIXIR_PURL => elixir_declarations(value, line),
            ERLANG_PURL => erlang_declarations(value, line),
            _ => continue,
        };
        if parsed.is_empty() {
            unclassified.push(no_version_data(path, line, purl, value)?);
        }
        declarations.extend(parsed);
    }
    Ok(declarations)
}

fn analyze_files_with_rules(
    context: &DetectorContext,
    files: Vec<String>,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let elixir_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(ELIXIR_PURL))
        .cloned()
        .collect();
    let erlang_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(ERLANG_PURL))
        .cloned()
        .collect();
    let package_rules = hex_package_rules(rules)?;
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    for file in files {
        let Some(contents) = read_utf8(&file) else {
            continue;
        };
        let path = relative_posix(&context.root, &file)?;
        let name = Path::new(&file)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned();
        let mut report =
            |rule: &Value, report_path: &str, line: f64, summary: &str| -> CoreResult<()> {
                findings.push(rule_finding(rule, report_path, line, summary)?);
                Ok(())
            };
        if name == ".tool-versions" || MISE_FILE_NAMES.contains(name.as_str()) {
            let declarations = if name == ".tool-versions" {
                parse_tool_versions(&contents)?
            } else {
                mise_elixir_declarations(&path, &contents, &mut unclassified)?
            };
            judge_runtime_declarations(
                &path,
                &declarations,
                &elixir_rules,
                &erlang_rules,
                &mut report,
            )?;
        } else if name == "mix.exs" {
            judge_mix_exs(&path, &contents, &elixir_rules, &package_rules, &mut report)?;
        } else if name == "mix.lock" {
            judge_mix_lock(&path, &contents, &package_rules, &mut report)?;
        }
    }
    sort_findings(&mut findings)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_files_with_rules(context, elixir_files(&context.root), rules)
}

pub fn analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let files = elixir_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let data = load_data_file("registry/elixir.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    analyze_files_with_rules(context, files, &rules)
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(analyze(context)?.findings)
}

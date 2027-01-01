//! Port of `src/detectors/cpp/index.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::cpp::parse_cmakelists::parse_cmake_lists;
use crate::port::detectors::cpp::parse_conan::{parse_conanfile_py, parse_conanfile_txt};
use crate::port::detectors::cpp::parse_vcpkg::parse_vcpkg_json;
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::sort_findings;
use crate::port::verdict::rule_covers;
use crate::types::{DetectorAnalysis, DetectorContext, DetectorFinding};
use serde_json::{Map, Value};
use std::path::Path;
use velella_ebb::purl::{PackageUrl, format_purl, purl_identity};
use velella_ebb::vers::parse_vers_lenient;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 11] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const CPP_FILES: [&str; 4] = [
    "CMakeLists.txt",
    "conanfile.txt",
    "conanfile.py",
    "vcpkg.json",
];
const CMAKE_PURL: &str = "pkg:generic/cmake";
const VCPKG_BASELINE_PURL: &str = "pkg:generic/vcpkg-baseline";

fn format(kind: &str, namespace: Option<&str>, name: &str) -> CoreResult<String> {
    format_purl(&PackageUrl {
        kind: kind.to_owned(),
        namespace: namespace.map(str::to_owned),
        name: name.to_owned(),
        version: None,
        qualifiers: None,
        subpath: None,
    })
    .map_err(|error| JsError::error(error.message))
}

pub fn conan_purl(name: &str) -> CoreResult<String> {
    format("conan", None, name)
}

pub fn vcpkg_purl(name: &str) -> CoreResult<String> {
    format("vcpkg", None, name)
}

pub fn language_standard_purl(language: &str) -> CoreResult<String> {
    format(
        "generic",
        None,
        if language == "c" {
            "c-standard"
        } else {
            "cxx-standard"
        },
    )
}

pub fn compiler_purl(language: &str, compiler: &str) -> CoreResult<String> {
    format(
        "generic",
        Some(&format!("{language}-compiler")),
        &compiler.to_lowercase(),
    )
}

pub fn rules_by_purl(rules: &[Value]) -> CoreResult<Value> {
    let mut map = Map::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(key) = purl_identity(purl) else {
            continue;
        };
        let entry = map.entry(key).or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(items) = entry {
            items.push(rule.clone());
        }
    }
    Ok(Value::Object(map))
}

fn grouped(rules: &[Value]) -> Map<String, Value> {
    match rules_by_purl(rules) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

fn rules_for<'a>(map: &'a Map<String, Value>, purl: &str) -> Vec<&'a Value> {
    map.get(purl)
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default()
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
    parse_vers_lenient(vers).is_ok_and(|parsed| parsed.all)
}

pub fn first_universal_rule(rules: &[Value]) -> Option<Value> {
    rules
        .iter()
        .find(|rule| covers_every_version(rule))
        .cloned()
}

pub fn to_finding(
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<DetectorFinding> {
    crate::port::rule_finding::rule_finding(rule, path, line, summary)
}

fn findings_for_cmake_group(
    by_purl: &Map<String, Value>,
    path: &str,
    declaration: &Value,
) -> CoreResult<Vec<DetectorFinding>> {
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
    if kind == "cmake-minimum-required" {
        let rules: Vec<Value> = rules_for(by_purl, CMAKE_PURL)
            .into_iter()
            .cloned()
            .collect();
        if let Some(rule) = first_matching_rule(&rules, value) {
            let summary = format!(
                "{path} declares cmake_minimum_required {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            return Ok(vec![to_finding(&rule, path, line, &summary)?]);
        }
        return Ok(Vec::new());
    }
    if kind == "language-standard" {
        let language = declaration
            .get("language")
            .and_then(Value::as_str)
            .unwrap_or("c");
        let variable = if language == "c" {
            "CMAKE_C_STANDARD"
        } else {
            "CMAKE_CXX_STANDARD"
        };
        let purl = language_standard_purl(language)?;
        let rules: Vec<Value> = rules_for(by_purl, &purl).into_iter().cloned().collect();
        if let Some(rule) = first_matching_rule(&rules, value) {
            let summary = format!(
                "{path} sets {variable} {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            return Ok(vec![to_finding(&rule, path, line, &summary)?]);
        }
        return Ok(Vec::new());
    }
    let language = declaration
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("c");
    let compiler = declaration
        .get("compiler")
        .and_then(Value::as_str)
        .unwrap_or("");
    let comparison = declaration
        .get("comparison")
        .and_then(Value::as_str)
        .unwrap_or("");
    let purl = compiler_purl(language, compiler)?;
    let rules: Vec<Value> = rules_for(by_purl, &purl).into_iter().cloned().collect();
    let Some(rule) = first_matching_rule(&rules, value) else {
        return Ok(Vec::new());
    };
    let display = if language == "c" { "C" } else { "C++" };
    let summary = format!(
        "{path} checks {compiler} {comparison} {value} for {display}. {}",
        rule.get("summary").and_then(Value::as_str).unwrap_or("")
    );
    Ok(vec![to_finding(&rule, path, line, &summary)?])
}

pub fn findings_for_cmake(
    by_purl: &Value,
    path: &str,
    declaration: &Value,
) -> CoreResult<Vec<DetectorFinding>> {
    let map = by_purl.as_object().cloned().unwrap_or_default();
    findings_for_cmake_group(&map, path, declaration)
}

fn findings_for_conan_group(
    by_purl: &Map<String, Value>,
    path: &str,
    declarations: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for declaration in declarations {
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
        let purl = conan_purl(name)?;
        let rules: Vec<Value> = rules_for(by_purl, &purl).into_iter().cloned().collect();
        if let Some(rule) = first_matching_rule(&rules, value) {
            let summary = format!(
                "{path} requires {name} {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            findings.push(to_finding(&rule, path, line, &summary)?);
        }
    }
    Ok(findings)
}

pub fn findings_for_conan(
    by_purl: &Value,
    path: &str,
    declarations: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let map = by_purl.as_object().cloned().unwrap_or_default();
    findings_for_conan_group(&map, path, declarations)
}

fn findings_for_vcpkg_group(
    by_purl: &Map<String, Value>,
    path: &str,
    declarations: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for declaration in declarations {
        let kind = declaration
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if kind == "vcpkg-baseline" {
            let value = declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("");
            let rules: Vec<Value> = rules_for(by_purl, VCPKG_BASELINE_PURL)
                .into_iter()
                .cloned()
                .collect();
            if let Some(rule) = first_matching_rule(&rules, value) {
                let summary = format!(
                    "{path} pins builtin-baseline {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                findings.push(to_finding(&rule, path, line, &summary)?);
            }
            continue;
        }
        let name = declaration
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let purl = vcpkg_purl(name)?;
        let rules: Vec<Value> = rules_for(by_purl, &purl).into_iter().cloned().collect();
        let value = declaration.get("value").and_then(Value::as_str);
        if let Some(value) = value {
            if let Some(rule) = first_matching_rule(&rules, value) {
                let summary = format!(
                    "{path} requires {name} {value} or newer. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                );
                findings.push(to_finding(&rule, path, line, &summary)?);
            }
        } else if let Some(rule) = first_universal_rule(&rules) {
            let summary = format!(
                "{path} depends on {name}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            findings.push(to_finding(&rule, path, line, &summary)?);
        }
    }
    Ok(findings)
}

pub fn findings_for_vcpkg(
    by_purl: &Value,
    path: &str,
    declarations: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let map = by_purl.as_object().cloned().unwrap_or_default();
    findings_for_vcpkg_group(&map, path, declarations)
}

fn cpp_files(root: &str) -> Vec<String> {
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
            } else if file_type.is_file() && CPP_FILES.contains(&name.as_str()) {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    let mut files = Vec::new();
    walk(Path::new(root), 0, &mut files);
    files
}

pub fn cpp_files_typed(root: &str) -> Vec<String> {
    cpp_files(root)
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
    let by_purl = grouped(rules);
    let mut findings = Vec::new();
    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let path = relative_posix(&context.root, &file)?;
        let name = Path::new(&file)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if name == "CMakeLists.txt" {
            for declaration in parse_cmake_lists(&contents)? {
                findings.extend(findings_for_cmake_group(&by_purl, &path, &declaration)?);
            }
        } else if name == "conanfile.txt" {
            findings.extend(findings_for_conan_group(
                &by_purl,
                &path,
                &parse_conanfile_txt(&contents)?,
            )?);
        } else if name == "conanfile.py" {
            findings.extend(findings_for_conan_group(
                &by_purl,
                &path,
                &parse_conanfile_py(&contents)?,
            )?);
        } else if name == "vcpkg.json" {
            findings.extend(findings_for_vcpkg_group(
                &by_purl,
                &path,
                &parse_vcpkg_json(&contents)?,
            )?);
        }
    }
    sort_findings(&mut findings)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified: Vec::new(),
    })
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_files_with_rules(context, cpp_files(&context.root), rules)
}

pub fn analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let files = cpp_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let data = load_data_file("registry/cpp.json")?;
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

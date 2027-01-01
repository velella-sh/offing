//! Port of `src/detectors/serverless/index.ts`.

use indexmap::IndexMap;
use serde_json::Value;
use std::path::Path;

use crate::port::collation::locale_compare;
use crate::port::detectors::kubernetes::index::repo_fs;
use crate::port::detectors::serverless::parse_code::parse_code;
use crate::port::detectors::serverless::parse_serverless_yml::{
    RuntimeDeclaration, parse_app_yaml, parse_serverless_yml,
};
use crate::port::detectors::serverless::parse_template;
use crate::port::detectors::serverless::parse_tf;
use crate::port::ebb_data::load_data_file;
use crate::port::required::CoreResult;
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs,
    DetectorUnclassifiedReference, SourceLocation,
};

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
// shortcut: source files past this are not read; raise it when a larger CDK or Pulumi monorepo needs it.
const MAXIMUM_CODE_FILES: usize = 2000;
const SKIPPED_DIRECTORIES: &[&str] = &[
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
    "cdk.out",
];
const TEMPLATE_NAMES: &[&str] = &["template.yaml", "template.yml"];
const SERVERLESS_YML: &str = "serverless.yml";
const AWS_PURL_PREFIX: &str = "pkg:generic/aws-lambda-runtime/";
const GCLOUD_PURL_PREFIX: &str = "pkg:generic/google-cloud-functions-runtime/";
const APP_ENGINE_PURL_PREFIX: &str = "pkg:generic/google-appengine-runtime/";
const AZURE_APP_SERVICE_PURL_PREFIX: &str = "pkg:generic/azure-app-service/";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerlessFileKind {
    Template,
    ServerlessYml,
    Tf,
    AppYaml,
    Code,
}

#[derive(Clone, Debug)]
pub struct ServerlessFile {
    pub path: String,
    pub kind: ServerlessFileKind,
}

fn code_file(name: &str) -> bool {
    let extensions = [".js", ".cjs", ".mjs", ".ts", ".cts", ".mts", ".py"];
    extensions.iter().any(|extension| {
        name.strip_suffix(extension)
            .is_some_and(|stem| !stem.ends_with(".d"))
    })
}

fn kind_of(name: &str) -> Option<ServerlessFileKind> {
    if TEMPLATE_NAMES.contains(&name) {
        return Some(ServerlessFileKind::Template);
    }
    if name == SERVERLESS_YML {
        return Some(ServerlessFileKind::ServerlessYml);
    }
    if name == "app.yaml" {
        return Some(ServerlessFileKind::AppYaml);
    }
    if name.ends_with(".tf") {
        return Some(ServerlessFileKind::Tf);
    }
    if code_file(name) {
        return Some(ServerlessFileKind::Code);
    }
    None
}

/// Candidate Serverless files, in walk order.
pub fn serverless_files(root: &str) -> Vec<ServerlessFile> {
    let mut files = Vec::new();
    let mut code_room: i64 = MAXIMUM_CODE_FILES as i64;
    let mut other_room: i64 = MAXIMUM_FILES as i64;
    fn walk(
        directory: &str,
        depth: usize,
        files: &mut Vec<ServerlessFile>,
        code_room: &mut i64,
        other_room: &mut i64,
    ) {
        if depth > MAXIMUM_DEPTH {
            return;
        }
        let entries = repo_fs::read_entries(directory);
        for entry in entries {
            if entry.is_symbolic_link {
                continue;
            }
            if entry.is_directory {
                if !SKIPPED_DIRECTORIES.contains(&entry.name.as_str()) {
                    walk(&entry.path, depth + 1, files, code_room, other_room);
                }
                continue;
            }
            let kind = entry
                .is_file
                .then(|| kind_of(&entry.name.to_lowercase()))
                .flatten();
            if let Some(kind) = kind {
                if kind == ServerlessFileKind::Code {
                    let old = *code_room;
                    *code_room -= 1;
                    if old > 0 {
                        files.push(ServerlessFile {
                            path: entry.path,
                            kind,
                        });
                    }
                } else {
                    let old = *other_room;
                    *other_room -= 1;
                    if old > 0 {
                        files.push(ServerlessFile {
                            path: entry.path,
                            kind,
                        });
                    }
                }
            }
        }
    }
    walk(root, 0, &mut files, &mut code_room, &mut other_room);
    files
}

struct ParsedFile {
    declarations: Vec<RuntimeDeclaration>,
    unknown: Vec<(String, usize)>,
}

fn parse_file(kind: ServerlessFileKind, path: &str, contents: &str) -> CoreResult<ParsedFile> {
    if kind == ServerlessFileKind::Code {
        let file_name = Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parsed = parse_code(&file_name, contents)?;
        return Ok(ParsedFile {
            declarations: parsed.declarations,
            unknown: parsed
                .unknown
                .into_iter()
                .map(|item| (item.reference, item.line))
                .collect(),
        });
    }
    let declarations = match kind {
        ServerlessFileKind::Template => parse_template::parse_template(contents)
            .into_iter()
            .map(|item| RuntimeDeclaration {
                value: item.value,
                line: item.line,
                platform: None,
                stack: None,
            })
            .collect(),
        ServerlessFileKind::ServerlessYml => parse_serverless_yml(contents),
        ServerlessFileKind::AppYaml => parse_app_yaml(contents),
        ServerlessFileKind::Tf => parse_tf::parse_tf(contents)
            .into_iter()
            .map(|item| RuntimeDeclaration {
                value: item.value,
                line: item.line,
                platform: item.platform,
                stack: item.stack,
            })
            .collect(),
        ServerlessFileKind::Code => unreachable!(),
    };
    Ok(ParsedFile {
        declarations,
        unknown: Vec::new(),
    })
}

/// Candidate Package URLs for a runtime identifier as written in the declaration.
pub fn candidate_purls(
    identifier: &str,
    platform: Option<&str>,
    stack: Option<&str>,
) -> Vec<String> {
    if let Some(stack) = stack.filter(|stack| !stack.is_empty()) {
        return vec![format!("{AZURE_APP_SERVICE_PURL_PREFIX}{stack}")];
    }
    let aws = format!("{AWS_PURL_PREFIX}{identifier}");
    let gcp = format!("{GCLOUD_PURL_PREFIX}{identifier}");
    if platform == Some("gae") {
        return vec![format!("{APP_ENGINE_PURL_PREFIX}{identifier}")];
    }
    if platform == Some("aws") {
        vec![aws]
    } else if platform == Some("gcp") {
        vec![gcp]
    } else {
        vec![aws, gcp]
    }
}

fn first_matching_rule(rules: &[Value], version: &str) -> Option<Value> {
    rules
        .iter()
        .find(|rule| rule_covers(rule, version).unwrap_or(false))
        .cloned()
}

fn rules_by_purl(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut grouped: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        grouped
            .entry(purl.to_owned())
            .or_default()
            .push(rule.clone());
    }
    grouped
}

fn finding_for(
    by_purl: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &RuntimeDeclaration,
) -> CoreResult<Option<DetectorFinding>> {
    for purl in candidate_purls(
        &declaration.value,
        declaration.platform.as_deref(),
        declaration.stack.as_deref(),
    ) {
        let rules = by_purl.get(&purl).map(Vec::as_slice).unwrap_or(&[]);
        let Some(rule) = first_matching_rule(rules, &declaration.value) else {
            continue;
        };
        let summary = format!(
            "{path} declares runtime {}. {}",
            declaration.value,
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        );
        return Ok(Some(rule_finding(
            &rule,
            path,
            declaration.line as f64,
            &summary,
        )?));
    }
    Ok(None)
}

/// Analyze a repository with an injected rule set.
pub fn serverless_detector_analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    let files = serverless_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = rules_by_purl(rules);
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    for file in files {
        let Some(contents) = repo_fs::read_text(&file.path) else {
            continue;
        };
        let path = crate::port::paths::relative_posix(&context.root, &file.path)?;
        let parsed = parse_file(file.kind, &file.path, &contents)?;
        for (reference, line) in parsed.unknown {
            unclassified.push(DetectorUnclassifiedReference {
                component: "serverless-runtime".to_owned(),
                reference,
                reason:
                    "the runtime is computed and Offing does not execute code, so it is unknown"
                        .to_owned(),
                location: SourceLocation {
                    path: path.clone(),
                    line: Some(line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
        }
        for declaration in &parsed.declarations {
            if let Some(finding) = finding_for(&by_purl, &path, declaration)? {
                findings.push(finding);
            }
        }
    }
    findings.sort_by(|left, right| {
        locale_compare(&left.location.path, &right.location.path)
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_compare(&left.id, &right.id))
    });
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

/// Analyze a repository with the active bundled registry.
pub fn serverless_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let registry = load_data_file("registry/serverless.json")?;
    let rules = registry
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    serverless_detector_analyze_with_rules(context, &rules)
}

pub fn serverless_detector_scan_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    Ok(serverless_detector_analyze_with_rules(context, rules)?.findings)
}

pub fn serverless_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(serverless_detector_analyze(context)?.findings)
}

#[derive(Clone, Copy, Debug)]
pub struct ServerlessDetector;

impl ServerlessDetector {
    pub const ID: &'static str = "serverless";

    pub fn inputs() -> DetectorInputs {
        DetectorInputs {
            file_names: Some(vec![
                "template.yaml".into(),
                "template.yml".into(),
                "serverless.yml".into(),
                "app.yaml".into(),
            ]),
            extensions: Some(vec![
                ".tf".into(),
                ".ts".into(),
                ".js".into(),
                ".mts".into(),
                ".cts".into(),
                ".mjs".into(),
                ".cjs".into(),
                ".py".into(),
            ]),
            directories: None,
            source_extensions: None,
        }
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        serverless_detector_scan(context)
    }

    pub fn analyze(&self, context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
        serverless_detector_analyze(context)
    }
}

pub fn serverless_detector() -> ServerlessDetector {
    ServerlessDetector
}

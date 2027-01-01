//! Port of `src/detectors/github-actions-local.ts`.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::types::{DetectorFinding, DetectorUnclassifiedReference, SourceLocation};

const MAX_DEPTH: usize = 10;
const MAXIMUM_FILE_BYTES: u64 = 1_000_000;

static LOCAL_USES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*(?:-\s*)?uses\s*:\s*["']?([.$]/[^\s#"']*)["']?(?:\s+#.*)?\s*$"#).unwrap()
});
static YAML_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.ya?ml$").unwrap());

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalFile {
    pub path: String,
    pub contents: String,
}

#[derive(Clone, Debug, Default)]
pub struct LocalReferences {
    pub actions: Vec<LocalFile>,
    pub chains: IndexMap<String, Vec<String>>,
    pub unclassified: Vec<DetectorUnclassifiedReference>,
    pub files: Vec<LocalFile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalUse {
    pub target: String,
    pub line: usize,
}

pub fn local_uses(contents: &str) -> Vec<LocalUse> {
    contents
        .split('\n')
        .enumerate()
        .filter_map(|(index, raw)| {
            let text = raw.strip_suffix('\r').unwrap_or(raw);
            let target = LOCAL_USES.captures(text)?.get(1)?.as_str().to_owned();
            Some(LocalUse {
                target,
                line: index + 1,
            })
        })
        .collect()
}

fn absolute(path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut parts = Vec::new();
    let mut prefix = None;
    for component in path.components() {
        match component {
            Component::Prefix(value) => prefix = Some(value),
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_os_string()),
        }
    }
    let mut result = match prefix {
        Some(prefix) => {
            let mut result = PathBuf::from(prefix.as_os_str());
            result.push("/");
            result
        }
        None => PathBuf::from("/"),
    };
    for part in parts {
        result.push(part);
    }
    result
}

fn resolve_path(base: &str, child: &str) -> PathBuf {
    normalize(&absolute(base).join(child))
}

pub fn outside(root: &str, path: &str) -> bool {
    let root = normalize(&absolute(root));
    let path = normalize(Path::new(path));
    match path.strip_prefix(&root) {
        Ok(rest) => rest
            .components()
            .any(|component| matches!(component, Component::ParentDir)),
        Err(_) => true,
    }
}

enum ReadAction {
    File(LocalFile),
    Refusal(String),
}

fn read_action(root: &str, folder: &str) -> CoreResult<ReadAction> {
    let directory = resolve_path(root, folder);
    if outside(root, &directory.to_string_lossy()) {
        return Ok(ReadAction::Refusal(
            "the path leaves the repository".to_owned(),
        ));
    }
    let real_root = std::fs::canonicalize(root).unwrap_or_else(|_| normalize(&absolute(root)));
    for name in ["action.yml", "action.yaml"] {
        let file = directory.join(name);
        let real = match std::fs::canonicalize(&file) {
            Ok(real) => real,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => return Err(JsError::error(error.to_string())),
        };
        if outside(&real_root.to_string_lossy(), &real.to_string_lossy()) {
            return Ok(ReadAction::Refusal(
                "the path leaves the repository".to_owned(),
            ));
        }
        let Ok(info) = std::fs::metadata(&real) else {
            continue;
        };
        if !info.is_file() {
            continue;
        }
        if info.len() > MAXIMUM_FILE_BYTES {
            return Ok(ReadAction::Refusal(
                "action.yml is too large to read".to_owned(),
            ));
        }
        let contents = std::fs::read(&real)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|error| JsError::error(error.to_string()))?;
        let path = relative_posix(root, &file.to_string_lossy())?;
        return Ok(ReadAction::File(LocalFile { path, contents }));
    }
    Ok(ReadAction::Refusal(
        "no action.yml is at this path in the repository".to_owned(),
    ))
}

fn target(
    root: &str,
    workflows: &HashMap<String, LocalFile>,
    name: &str,
) -> CoreResult<ReadAction> {
    if !YAML_NAME.is_match(name) {
        return read_action(root, name);
    }
    Ok(match workflows.get(name) {
        Some(file) => ReadAction::File(file.clone()),
        None => ReadAction::Refusal("no workflow file is at this path".to_owned()),
    })
}

struct Walk<'a> {
    root: &'a str,
    workflows: &'a HashMap<String, LocalFile>,
    seen: HashSet<String>,
    result: LocalReferences,
}

#[derive(Clone)]
struct Node {
    file: LocalFile,
    chain: Vec<String>,
    above: Vec<String>,
}

fn refusal(node: &Node, above: &[String], next: &str, seen: &HashSet<String>) -> Option<String> {
    if above.iter().any(|entry| entry == next) {
        return Some("the reference is part of a cycle".to_owned());
    }
    if !seen.contains(next) && node.chain.len() > MAX_DEPTH {
        return Some(format!(
            "local references are nested more than {MAX_DEPTH} deep"
        ));
    }
    None
}

fn walk(state: &mut Walk<'_>, starts: &[LocalFile]) -> CoreResult<()> {
    let mut queue: Vec<Node> = starts
        .iter()
        .map(|file| Node {
            file: file.clone(),
            chain: vec![file.path.clone()],
            above: Vec::new(),
        })
        .collect();
    for file in starts {
        state.seen.insert(file.path.clone());
    }
    let mut index = 0usize;
    while index < queue.len() {
        let node = queue[index].clone();
        index += 1;
        for reference in local_uses(&node.file.contents) {
            let next = target(state.root, state.workflows, &reference.target[2..])?;
            let mut above = node.above.clone();
            above.push(node.file.path.clone());
            let (next_file, reason) = match next {
                ReadAction::Refusal(reason) => (None, Some(reason)),
                ReadAction::File(file) => {
                    let reason = refusal(&node, &above, &file.path, &state.seen);
                    (Some(file), reason)
                }
            };
            if let Some(reason) = &reason {
                let reason = if node.chain.len() > 1 {
                    format!("{reason} (used through {})", node.chain.join(" > "))
                } else {
                    reason.clone()
                };
                state
                    .result
                    .unclassified
                    .push(DetectorUnclassifiedReference {
                        component: reference.target.clone(),
                        reference: reference.target.clone(),
                        reason,
                        location: SourceLocation {
                            path: node.file.path.clone(),
                            line: Some(reference.line as f64),
                            column: None,
                            json_pointer: None,
                        },
                    });
            }
            let Some(next_file) = next_file else {
                continue;
            };
            if reason.is_some() || state.seen.contains(&next_file.path) {
                continue;
            }
            state.seen.insert(next_file.path.clone());
            let mut chain = node.chain.clone();
            chain.push(reference.target.clone());
            state
                .result
                .chains
                .insert(next_file.path.clone(), chain.clone());
            if !state.workflows.contains_key(&next_file.path) {
                state.result.actions.push(next_file.clone());
            }
            queue.push(Node {
                file: next_file,
                chain,
                above,
            });
        }
    }
    Ok(())
}

/// Follows every `./` and `$/` reference of the workflows, breadth first.
pub fn follow_local_references(root: &str, files: &[String]) -> CoreResult<LocalReferences> {
    let mut workflows = Vec::new();
    for file in files {
        let contents = std::fs::read(file)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|error| JsError::error(error.to_string()))?;
        workflows.push(LocalFile {
            path: relative_posix(root, file)?,
            contents,
        });
    }
    let called: HashSet<String> = workflows
        .iter()
        .flat_map(|file| {
            local_uses(&file.contents)
                .into_iter()
                .map(|use_entry| use_entry.target[2..].to_owned())
        })
        .collect();
    let map: HashMap<String, LocalFile> = workflows
        .iter()
        .map(|file| (file.path.clone(), file.clone()))
        .collect();
    let mut state = Walk {
        root,
        workflows: &map,
        seen: HashSet::new(),
        result: LocalReferences::default(),
    };
    let starts: Vec<LocalFile> = workflows
        .iter()
        .filter(|file| !called.contains(&file.path))
        .cloned()
        .collect();
    walk(&mut state, &starts)?;
    for file in &workflows {
        if !state.seen.contains(&file.path) {
            walk(&mut state, std::slice::from_ref(file))?;
        }
    }
    state.result.files = workflows;
    state.result.files.extend(state.result.actions.clone());
    Ok(state.result)
}

/// Adds to each finding the chain that reaches its file.
pub fn with_local_paths(findings: &mut [DetectorFinding], chains: &IndexMap<String, Vec<String>>) {
    for finding in findings {
        if let Some(chain) = chains.get(&finding.location.path) {
            finding.dependency_path = Some(chain.clone());
        }
    }
}

#[allow(dead_code)]
fn _value(_: Value) {}

//! Port of `src/instruction-audit/discover.ts`.

use crate::port::config::{CONFIG_FILE_NAME, matches_ignore_pattern, validate_config};
use crate::port::offing_error::{PortResult, js_join, js_json_parse, node_fs_error};
use crate::port::paths::child_posix_path;
use crate::port::test_runners::files::read_runner_text;
use crate::port::workspaces::SKIPPED_DIRECTORIES;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;

const MAX_ENTRIES: usize = 20_000;
const MAX_FILES: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub path: String,
    pub family: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputIssue {
    pub path: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    pub root: String,
    pub candidates: Vec<Candidate>,
    pub issues: Vec<InputIssue>,
}

#[derive(Clone, Debug)]
struct IgnoreScope {
    prefix: usize,
    patterns: Vec<String>,
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn utf16_slice_from(text: &str, start: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if start >= units.len() {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..])
}

fn has_rule_prefix(path: &str, marker: &str) -> bool {
    if let Some(rest) = path.strip_prefix(marker)
        && !rest.is_empty()
    {
        return true;
    }
    let needle = format!("/{marker}");
    if let Some(index) = path.find(&needle) {
        let rest = &path[index + needle.len()..];
        return !rest.is_empty();
    }
    false
}

fn ends_with_segment(path: &str, marker: &str) -> bool {
    path == marker
        || path
            .strip_suffix(marker)
            .is_some_and(|prefix| prefix.ends_with('/'))
}

pub fn instruction_family(path: &str, name: &str) -> Option<&'static str> {
    if has_rule_prefix(path, ".cursor/rules/") {
        return Some("cursor");
    }
    if ends_with_segment(path, ".github/copilot-instructions.md") {
        return Some("copilot");
    }
    match name {
        "AGENTS.md" => Some("agents"),
        "CLAUDE.md" => Some("claude"),
        "SKILL.md" => Some("skill"),
        _ => None,
    }
}

fn skipped_directory(name: &str) -> bool {
    SKIPPED_DIRECTORIES.contains(&name) || matches!(name, "bower_components" | ".svn")
}

fn ignores(directory: &str, prefix: &str, issues: &mut Vec<InputIssue>) -> PortResult<Vec<String>> {
    let file = js_join(&[directory, CONFIG_FILE_NAME]);
    let info = match fs::symlink_metadata(&file) {
        Ok(info) => info,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(node_fs_error(&error, "lstat", &file)),
    };
    let invalid = |issues: &mut Vec<InputIssue>| {
        issues.push(InputIssue {
            path: child_posix_path(prefix, CONFIG_FILE_NAME)
                .unwrap_or_else(|_| CONFIG_FILE_NAME.to_owned()),
            reason: "invalid-ignore-config".to_owned(),
        });
    };
    let content = if info.is_file() {
        read_runner_text(&file, Some(&Value::from(64_000))).unwrap_or_default()
    } else {
        None
    };
    let Some(content) = content else {
        invalid(issues);
        return Ok(Vec::new());
    };
    let parsed = match js_json_parse(&content) {
        Ok(value) => value,
        Err(_) => {
            invalid(issues);
            return Ok(Vec::new());
        }
    };
    let config = match validate_config(&parsed, Some(CONFIG_FILE_NAME)) {
        Ok(config) => config,
        Err(_) => {
            invalid(issues);
            return Ok(Vec::new());
        }
    };
    let patterns = config
        .get("ignore")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Ok(patterns)
}

fn is_ignored(path: &str, scopes: &[IgnoreScope]) -> bool {
    scopes
        .iter()
        .any(|scope| matches_ignore_pattern(&scope.patterns, &utf16_slice_from(path, scope.prefix)))
}

struct InstructionDiscovery {
    candidates: Vec<Candidate>,
    issues: Vec<InputIssue>,
    entries: usize,
    exhausted: bool,
}

impl InstructionDiscovery {
    fn new() -> Self {
        Self {
            candidates: Vec::new(),
            issues: Vec::new(),
            entries: 0,
            exhausted: false,
        }
    }

    fn walk(&mut self, directory: &str, prefix: &str, inherited: &[IgnoreScope]) {
        let mut entries: Vec<(String, fs::FileType)> = match fs::read_dir(directory) {
            Ok(entries) => entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let file_type = entry.file_type().ok()?;
                    Some((name, file_type))
                })
                .collect(),
            Err(_) => {
                self.issues.push(InputIssue {
                    path: if prefix.is_empty() {
                        ".".to_owned()
                    } else {
                        prefix.to_owned()
                    },
                    reason: "unreadable".to_owned(),
                });
                return;
            }
        };
        let patterns = match ignores(directory, prefix, &mut self.issues) {
            Ok(patterns) => patterns,
            Err(_) => {
                self.issues.push(InputIssue {
                    path: if prefix.is_empty() {
                        ".".to_owned()
                    } else {
                        prefix.to_owned()
                    },
                    reason: "unreadable".to_owned(),
                });
                return;
            }
        };
        let mut scopes = inherited.to_vec();
        if !patterns.is_empty() {
            scopes.push(IgnoreScope {
                prefix: if prefix.is_empty() {
                    0
                } else {
                    utf16_len(prefix) + 1
                },
                patterns,
            });
        }
        entries.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
        for (name, file_type) in entries {
            if self.exhausted {
                return;
            }
            self.entries += 1;
            if self.entries > MAX_ENTRIES || self.candidates.len() >= MAX_FILES {
                self.issues.push(InputIssue {
                    path: if prefix.is_empty() {
                        ".".to_owned()
                    } else {
                        prefix.to_owned()
                    },
                    reason: "discovery-limit".to_owned(),
                });
                self.exhausted = true;
                return;
            }
            let path = match child_posix_path(prefix, &name) {
                Ok(path) => path,
                Err(_) => continue,
            };
            let is_directory = file_type.is_dir();
            let is_symlink = file_type.is_symlink();
            let is_file = file_type.is_file();
            let ignored_path = if is_directory {
                format!("{path}/")
            } else {
                path.clone()
            };
            if is_ignored(&ignored_path, &scopes) {
                continue;
            }
            let family = instruction_family(&path, &name);
            if is_directory {
                if !skipped_directory(&name) {
                    let child = Path::new(directory).join(&name);
                    self.walk(&child.to_string_lossy(), &path, &scopes);
                }
            } else if is_symlink {
                self.issues.push(InputIssue {
                    path,
                    reason: "symlink".to_owned(),
                });
            } else if let Some(family) = family {
                let cursor_format_ok =
                    family != "cursor" || name.ends_with(".md") || name.ends_with(".mdc");
                if !is_file || !cursor_format_ok {
                    self.issues.push(InputIssue {
                        path,
                        reason: "unsupported-format".to_owned(),
                    });
                } else {
                    self.candidates.push(Candidate {
                        path,
                        family: family.to_owned(),
                    });
                }
            }
        }
    }
}

pub fn discover_instructions(target: &str) -> PortResult<Discovery> {
    let root_path =
        fs::canonicalize(target).map_err(|error| node_fs_error(&error, "realpath", target))?;
    let root = root_path.to_string_lossy().into_owned();
    let mut scan = InstructionDiscovery::new();
    scan.walk(&root, "", &[]);
    Ok(Discovery {
        root,
        candidates: scan.candidates,
        issues: scan.issues,
    })
}

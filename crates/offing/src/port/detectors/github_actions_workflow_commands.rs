//! Port of `src/detectors/github-actions-workflow-commands.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::port::collation::locale_compare;
use crate::port::detectors::github_actions_matrix::{
    Document, Node, NodeKind, Scalar, ScalarType, ScalarValue, follow, map_get, parse_document,
};
use crate::port::detectors::github_actions_runtime::action_runtime_finding;
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::rule_finding;
use crate::port::source_files::source_files;
use crate::types::DetectorFinding;

pub const WORKFLOW_COMMAND_PREFIX: &str = "github-actions.workflow-command.";

pub fn workflow_command_file(command: &str) -> Option<&'static str> {
    match command {
        "set-output" => Some("GITHUB_OUTPUT"),
        "save-state" => Some("GITHUB_STATE"),
        "set-env" => Some("GITHUB_ENV"),
        "add-path" => Some("GITHUB_PATH"),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowRunLine {
    pub line: usize,
    pub script: String,
    pub shell: String,
    pub start: usize,
    pub end: usize,
    pub inline: bool,
    pub editable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowRunScript {
    pub script: String,
    pub shell: String,
    pub line: usize,
    pub literal: bool,
}

fn without_comment(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut quote = '\0';
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' && quote != '\'' {
            index += 2;
            continue;
        }
        if quote != '\0' {
            if ch == quote {
                quote = '\0';
            }
            index += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = ch;
        } else if ch == '#' && (index == 0 || chars[index - 1].is_whitespace()) {
            return chars[..index].iter().collect();
        }
        index += 1;
    }
    line.to_owned()
}

static COMMAND_PATTERN: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"::(set-output|save-state|set-env|add-path)(?=\s|::)").unwrap()
});

pub fn commands_on_line(script: &str) -> Vec<String> {
    let cleaned = without_comment(script);
    let mut found: Vec<String> = Vec::new();
    for result in COMMAND_PATTERN.captures_iter(&cleaned) {
        let Ok(captures) = result else { continue };
        if let Some(command) = captures.get(1) {
            let text = command.as_str().to_owned();
            if workflow_command_file(&text).is_some() && !found.contains(&text) {
                found.push(text);
            }
        }
    }
    found
}

fn scalar_string(node: &Node, document: &Document) -> Option<String> {
    let node = follow(document, Some(node))?;
    match &node.kind {
        NodeKind::Scalar(Scalar {
            value: ScalarValue::String(text),
            ..
        }) => Some(text.clone()),
        _ => None,
    }
}

fn default_shell(document: &Document, map: &Node) -> Option<String> {
    let defaults = map_get(map, "defaults")?;
    let defaults = follow(document, Some(defaults))?;
    let run = map_get(&defaults, "run")?;
    let run = follow(document, Some(run))?;
    let shell = map_get(&run, "shell")?;
    scalar_string(shell, document)
}

fn runner_shell(document: &Document, job: &Node) -> String {
    static PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:ubuntu|macos)-[\w.-]+$").unwrap());
    let Some(runner) = map_get(job, "runs-on") else {
        return String::new();
    };
    let Some(runner) = scalar_string(runner, document) else {
        return String::new();
    };
    if PATTERN.is_match(&runner) {
        "bash".to_owned()
    } else {
        String::new()
    }
}

fn step_runs(document: &Document, steps: Option<&Node>, shell: &str) -> Vec<(Node, String)> {
    let Some(steps) = steps.and_then(|node| follow(document, Some(node))) else {
        return Vec::new();
    };
    let Some(items) = steps.seq_items() else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for step in items {
        let Some(step) = follow(document, Some(step)) else {
            continue;
        };
        if !step.is_map() {
            continue;
        }
        let Some(run) = map_get(&step, "run") else {
            continue;
        };
        let run = follow(document, Some(run));
        let Some(run) = run else { continue };
        if scalar_string(&run, document).is_none() {
            continue;
        }
        let effective = if map_get(&step, "shell").is_some() {
            let shell_node = map_get(&step, "shell").and_then(|node| follow(document, Some(node)));
            shell_node
                .and_then(|node| match &node.kind {
                    NodeKind::Scalar(Scalar {
                        value: ScalarValue::String(text),
                        ..
                    }) => Some(text.clone()),
                    _ => None,
                })
                .unwrap_or_default()
        } else {
            shell.to_owned()
        };
        result.push((run, effective));
    }
    result
}

fn runs_in(document: &Document, root: &Node, composite: bool) -> Vec<(Node, String)> {
    if composite {
        let Some(runs) = map_get(root, "runs") else {
            return Vec::new();
        };
        let Some(runs) = follow(document, Some(runs)) else {
            return Vec::new();
        };
        if !runs.is_map() {
            return Vec::new();
        }
        let using = map_get(&runs, "using").and_then(|node| scalar_string(node, document));
        if using.as_deref() != Some("composite") {
            return Vec::new();
        }
        return step_runs(document, map_get(&runs, "steps"), "");
    }
    let Some(jobs) = map_get(root, "jobs") else {
        return Vec::new();
    };
    let Some(jobs) = follow(document, Some(jobs)) else {
        return Vec::new();
    };
    if !jobs.is_map() {
        return Vec::new();
    }
    let workflow_shell = default_shell(document, root);
    let mut result = Vec::new();
    for entry in jobs.map_entries().unwrap_or(&[]) {
        let Some(job) = follow(document, Some(&entry.value)) else {
            continue;
        };
        if !job.is_map() {
            continue;
        }
        let shell = default_shell(document, &job)
            .or_else(|| workflow_shell.clone())
            .unwrap_or_else(|| runner_shell(document, &job));
        result.extend(step_runs(document, map_get(&job, "steps"), &shell));
    }
    result
}

fn utf16_index(contents: &str, byte: usize) -> usize {
    contents[..byte.min(contents.len())].encode_utf16().count()
}

fn utf16_slice(contents: &str, byte: usize, utf16_offset: usize) -> usize {
    let prefix = &contents[..byte.min(contents.len())];
    prefix.encode_utf16().count() + utf16_offset
}

fn plain_end(text: &str) -> usize {
    let trimmed = text.trim_end();
    let bytes = trimmed.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'#' && index > 0 && bytes[index - 1].is_ascii_whitespace() {
            return trimmed[..index].trim_end().len();
        }
        index += 1;
    }
    trimmed.len()
}

fn quoted_end(text: &str, quote: char) -> usize {
    let mut chars = text.char_indices();
    if chars.next().is_none() {
        return 0;
    }
    let mut end = 0usize;
    while let Some((index, ch)) = chars.next() {
        end = index + ch.len_utf8();
        if quote == '"' {
            if ch == '\\' {
                if let Some((next_index, next)) = chars.next() {
                    end = next_index + next.len_utf8();
                }
            } else if ch == '"' {
                break;
            }
        } else if ch == '\'' {
            if let Some((next_index, next)) = chars.next() {
                if next == '\'' {
                    end = next_index + next.len_utf8();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }
    end
}

fn flow_end(text: &str) -> usize {
    let mut depth = 0i32;
    let mut quote = '\0';
    let mut chars = text.char_indices().peekable();
    let mut end = 0usize;
    while let Some((index, ch)) = chars.next() {
        end = index + ch.len_utf8();
        if quote != '\0' {
            if quote == '"' && ch == '\\' {
                if let Some((next_index, next)) = chars.next() {
                    end = next_index + next.len_utf8();
                }
            } else if ch == quote {
                quote = '\0';
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = ch,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    end
}

/// The source byte range of a scalar node in the original contents.
pub fn scalar_range(contents: &str, node: &Node) -> Option<(usize, usize)> {
    let start = node.offset;
    if start > contents.len() {
        return None;
    }
    let scalar_type = node.scalar()?.scalar_type;
    let line_start = contents[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = contents[start..]
        .find('\n')
        .map(|i| start + i)
        .unwrap_or(contents.len());
    match scalar_type {
        ScalarType::BlockLiteral | ScalarType::BlockFolded => {
            let leading = contents[line_start..]
                .chars()
                .take_while(|ch| *ch == ' ')
                .count();
            let mut cursor = if line_end < contents.len() {
                line_end + 1
            } else {
                line_end
            };
            let mut end = start;
            while cursor < contents.len() {
                let next_end = contents[cursor..]
                    .find('\n')
                    .map(|i| cursor + i)
                    .unwrap_or(contents.len());
                let raw = &contents[cursor..next_end];
                let text = raw.strip_suffix('\r').unwrap_or(raw);
                if text.trim().is_empty() {
                    cursor = if next_end < contents.len() {
                        next_end + 1
                    } else {
                        next_end
                    };
                    continue;
                }
                let indent = text.chars().take_while(|ch| *ch == ' ').count();
                if indent <= leading {
                    break;
                }
                end = if next_end < contents.len() {
                    next_end + 1
                } else {
                    next_end
                };
                cursor = if next_end < contents.len() {
                    next_end + 1
                } else {
                    next_end
                };
            }
            Some((start, end))
        }
        ScalarType::QuoteDouble => {
            let text = &contents[start..line_end];
            Some((start, start + quoted_end(text, '"')))
        }
        ScalarType::QuoteSingle => {
            let text = &contents[start..line_end];
            Some((start, start + quoted_end(text, '\'')))
        }
        ScalarType::Plain => {
            let text = &contents[start..line_end];
            if text.starts_with('[') || text.starts_with('{') {
                Some((start, start + flow_end(text)))
            } else {
                Some((start, start + plain_end(text.trim_end_matches('\r'))))
            }
        }
    }
}

fn balanced_quotes(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let mut quote = '\0';
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' && quote != '\'' {
            index += 2;
            continue;
        }
        if quote != '\0' {
            if ch == quote {
                quote = '\0';
            }
        } else if ch == '"' || ch == '\'' {
            quote = ch;
        } else if ch == '#' && (index == 0 || chars[index - 1].is_whitespace()) {
            break;
        }
        index += 1;
    }
    quote == '\0'
}

fn run_lines(run: &Node, shell: &str, contents: &str) -> Vec<WorkflowRunLine> {
    let Some(scalar) = run.scalar() else {
        return Vec::new();
    };
    let value = match &scalar.value {
        ScalarValue::String(text) => text.clone(),
        _ => return Vec::new(),
    };
    let Some((start, end)) = scalar_range(contents, run) else {
        return Vec::new();
    };
    let first_line = run.line;
    let block = matches!(
        scalar.scalar_type,
        ScalarType::BlockLiteral | ScalarType::BlockFolded
    );
    let raw = &contents[start..end];
    let safe = !(value.contains("\\\n")
        || value.contains("\\\r\n")
        || value.contains("<<")
        || value.contains("${{")
        || value.split('\n').any(|line| !balanced_quotes(line)));
    let start_utf16 = utf16_index(contents, start);
    if !block && !raw.contains('\n') {
        return vec![WorkflowRunLine {
            line: first_line,
            script: value,
            shell: shell.to_owned(),
            start: start_utf16,
            end: utf16_index(contents, end),
            inline: true,
            editable: safe,
        }];
    }
    let mut offset = start;
    let mut result = Vec::new();
    for (index, text) in raw.split('\n').enumerate() {
        let position = offset;
        offset += text.len() + 1;
        if block && index == 0 {
            continue;
        }
        let trimmed_start = text.trim_start();
        let indent = text.len() - trimmed_start.len();
        let cr_trimmed = text.strip_suffix('\r').unwrap_or(text);
        let script = crate::port::required::js_trim(text).to_owned();
        result.push(WorkflowRunLine {
            line: first_line + index,
            script,
            shell: shell.to_owned(),
            start: utf16_slice(contents, position, utf16_index(text, indent)),
            end: utf16_slice(
                contents,
                position,
                utf16_index(cr_trimmed, cr_trimmed.len()),
            ),
            inline: false,
            editable: safe && scalar.scalar_type == ScalarType::BlockLiteral,
        });
    }
    result
}

pub fn workflow_run_lines(contents: &str, composite: bool) -> Vec<WorkflowRunLine> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    runs_in(&document, &document.contents, composite)
        .into_iter()
        .flat_map(|(run, shell)| run_lines(&run, &shell, contents))
        .collect()
}

/// Every `run` script of a workflow or composite action, whole, as YAML reads it.
pub fn workflow_run_scripts(contents: &str) -> Vec<WorkflowRunScript> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let composite = map_get(&document.contents, "jobs").is_none();
    runs_in(&document, &document.contents, composite)
        .into_iter()
        .filter_map(|(run, shell)| {
            let scalar = run.scalar()?;
            let script = match &scalar.value {
                ScalarValue::String(text) => text.clone(),
                _ => return None,
            };
            Some(WorkflowRunScript {
                script,
                shell,
                line: run.line,
                literal: scalar.scalar_type == ScalarType::BlockLiteral,
            })
        })
        .collect()
}

pub fn is_workflow_command_path(path: &str) -> bool {
    static WORKFLOW: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\.github/workflows/[^/]+\.ya?ml$").unwrap());
    static ACTION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(?:^|/)action\.ya?ml$").unwrap());
    WORKFLOW.is_match(path) || ACTION.is_match(path)
}

const NON_ACTION_DIRECTORIES: [&str; 4] = ["fixtures", "__fixtures__", "testdata", "vendor"];

pub fn workflow_command_findings(
    root: &str,
    node_legacy: Option<&Value>,
) -> CoreResult<Vec<DetectorFinding>> {
    let registry = load_data_file("registry/github-actions.json")?;
    let rules: Vec<Value> = registry
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut files = source_files(root, &json!({"include": ["yaml"]}), None)?;
    files.retain(|file| {
        file.get("path")
            .and_then(Value::as_str)
            .is_some_and(is_workflow_command_path)
    });
    files.sort_by(|left, right| {
        locale_compare(
            left.get("path").and_then(Value::as_str).unwrap_or(""),
            right.get("path").and_then(Value::as_str).unwrap_or(""),
        )
    });
    let mut findings = Vec::new();
    for file in files {
        let path = file
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let absolute = file
            .get("absolutePath")
            .and_then(Value::as_str)
            .unwrap_or("");
        let contents = std::fs::read(absolute)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|error| JsError::error(error.to_string()))?;
        let action_metadata = !path.starts_with(".github/workflows/");
        if action_metadata
            && !path
                .split('/')
                .any(|segment| NON_ACTION_DIRECTORIES.contains(&segment))
            && let Some(runtime) = action_runtime_finding(&contents, &path, node_legacy, &rules)?
        {
            findings.push(runtime);
        }
        for entry in workflow_run_lines(&contents, action_metadata) {
            for command in commands_on_line(&entry.script) {
                let id = format!("{WORKFLOW_COMMAND_PREFIX}{command}");
                let Some(rule) = rules
                    .iter()
                    .find(|rule| rule.get("id").and_then(Value::as_str) == Some(id.as_str()))
                else {
                    continue;
                };
                let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                findings.push(rule_finding(rule, &path, entry.line as f64, summary)?);
            }
        }
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_commands_without_comments() {
        assert_eq!(
            commands_on_line("echo \"::set-output name=a::b\" # ::set-env x::y")
                .into_iter()
                .collect::<Vec<_>>(),
            vec!["set-output".to_owned()]
        );
        assert!(is_workflow_command_path(".github/workflows/ci.yml"));
    }
}

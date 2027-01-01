//! Port of `src/detectors/container/parse-dockerfile.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::offing_error::{js_trim, js_trim_end, js_trim_start};

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DockerfileDeclaration {
    Image {
        value: String,
        line: usize,
    },
    Dynamic {
        value: String,
        line: usize,
    },
    Runtime {
        runtime: String,
        value: String,
        line: usize,
    },
    Maintainer {
        value: String,
        line: usize,
    },
    LegacyEnv {
        key: String,
        value: String,
        line: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicalSpan {
    pub start: usize,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicalLine {
    pub text: String,
    pub line: usize,
    pub spans: Vec<LogicalSpan>,
}

impl LogicalLine {
    pub fn as_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

struct HereDocument {
    delimiter: String,
    strip_tabs: bool,
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn heredoc_starts(text: &str) -> Vec<HereDocument> {
    let lower = text.to_ascii_lowercase();
    let prefix = ["run", "copy", "add"]
        .iter()
        .find(|command| lower.starts_with(**command));
    let Some(prefix) = prefix else {
        return Vec::new();
    };
    let bytes = text.as_bytes();
    if bytes.len() <= prefix.len() || !bytes[prefix.len()].is_ascii_whitespace() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut index = prefix.len();
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'"' {
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index += 2;
                    continue;
                }
                let current = bytes[index];
                index += 1;
                if current == b'"' {
                    break;
                }
            }
            continue;
        }
        if byte == b'\'' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'\'' {
                index += 1;
            }
            if index < bytes.len() {
                index += 1;
            }
            continue;
        }
        if byte == b'<' {
            let before = index.checked_sub(1).map(|i| bytes[i]);
            if before != Some(b'\\')
                && before != Some(b'<')
                && bytes.get(index + 1) == Some(&b'<')
                && bytes.get(index + 2) != Some(&b'<')
            {
                let mut cursor = index + 2;
                let mut strip_tabs = false;
                if bytes.get(cursor) == Some(&b'-') {
                    strip_tabs = true;
                    cursor += 1;
                }
                while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
                    cursor += 1;
                }
                let quote = match bytes.get(cursor) {
                    Some(b'"') | Some(b'\'') => {
                        let q = bytes[cursor];
                        cursor += 1;
                        Some(q)
                    }
                    _ => None,
                };
                let start = cursor;
                while bytes
                    .get(cursor)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
                {
                    cursor += 1;
                }
                let delimiter = &text[start..cursor];
                let closing_ok = quote.map(|q| bytes.get(cursor) == Some(&q)).unwrap_or(true);
                let after = if quote.is_some() { cursor + 1 } else { cursor };
                let end_ok = bytes.get(after).is_none_or(|b| b.is_ascii_whitespace());
                if !delimiter.is_empty() && closing_ok && end_ok {
                    found.push(HereDocument {
                        delimiter: delimiter.to_owned(),
                        strip_tabs,
                    });
                    index = after;
                    continue;
                }
            }
        }
        index += 1;
    }
    found
}

pub fn logical_lines(contents: &str) -> Vec<LogicalLine> {
    let mut result = Vec::new();
    let mut pending: Option<LogicalLine> = None;
    let mut heredocs: Vec<HereDocument> = Vec::new();
    for (index, raw) in contents.split('\n').enumerate() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(heredoc) = heredocs.first() {
            let compared = if heredoc.strip_tabs {
                raw.trim_start_matches('\t')
            } else {
                raw
            };
            if compared == heredoc.delimiter {
                heredocs.remove(0);
            }
            continue;
        }
        if utf16_len(raw) > MAXIMUM_LINE_LENGTH {
            pending = None;
            continue;
        }
        if js_trim_start(raw).starts_with('#') {
            continue;
        }
        let trimmed_end = js_trim_end(raw);
        let continued = trimmed_end.ends_with('\\');
        let piece = if continued {
            &trimmed_end[..trimmed_end.len() - 1]
        } else {
            raw
        };
        let piece = js_trim(piece);
        match pending.as_mut() {
            Some(current) => {
                current.spans.push(LogicalSpan {
                    start: utf16_len(&current.text) + 1,
                    line: index + 1,
                });
                current.text.push(' ');
                current.text.push_str(piece);
            }
            None => {
                pending = Some(LogicalLine {
                    text: piece.to_owned(),
                    line: index + 1,
                    spans: vec![LogicalSpan {
                        start: 0,
                        line: index + 1,
                    }],
                });
            }
        }
        if !continued && let Some(line) = pending.take() {
            heredocs = heredoc_starts(&line.text);
            result.push(line);
        }
    }
    result
}

static LITERAL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v?\d+(?:\.\d+){0,3}(?:[-+][A-Za-z0-9][A-Za-z0-9._+-]*)?$").unwrap()
});
static RUN_INSTALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|&&)\s*(?:(nvm|pyenv)\s+install\s+([^\s;&|]+)|(sdk|asdf)\s+install\s+([^\s;&|]+)\s+([^\s;&|]+))")
        .unwrap()
});
static LEGACY_INSTRUCTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:ONBUILD\s+)?(MAINTAINER|ENV)\s+([\s\S]+)$").unwrap());
static ARG_NAME: &str = r"[A-Za-z_][A-Za-z0-9_]*";
static ARG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)^ARG\s+({ARG_NAME})(?:=(.*))?$")).unwrap());
static VARIABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\$(?:\{{({ARG_NAME})\}}|({ARG_NAME}))")).unwrap());
static SAFE_ARG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^[^\s"'\\`]*$"#).unwrap());
static FROM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^FROM\s+(?:--[^\s]+\s+)*(\S+)(?:\s+AS\s+([A-Za-z0-9_.-]+))?$").unwrap()
});
static COPY_FROM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^COPY\s+(?:--[^\s]+\s+)*?--from=(\S+)\s+").unwrap());
static LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^LABEL\s+(.+)$").unwrap());
static LABEL_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:^|\s)([^\s=]+)=(?:"((?:\\.|[^"\\])*)"|'([^']*)'|([^\s]+))"#).unwrap()
});

fn literal_version(token: &str) -> Option<String> {
    let quote = token.chars().next();
    let value = if matches!(quote, Some('"') | Some('\'')) {
        let q = quote.unwrap();
        if token.ends_with(q) && token.len() >= 2 {
            &token[1..token.len() - 1]
        } else {
            ""
        }
    } else {
        token
    };
    if utf16_len(value) <= 64 && LITERAL_VERSION.is_match(value) {
        Some(value.to_owned())
    } else {
        None
    }
}

fn utf16_index(text: &str, byte_index: usize) -> usize {
    let end = byte_index.min(text.len());
    text[..end].encode_utf16().count()
}

pub fn line_at(logical: &LogicalLine, offset: usize) -> usize {
    for span in logical.spans.iter().rev() {
        if span.start <= offset {
            return span.line;
        }
    }
    logical.line
}

fn runtime_pins(logical: &LogicalLine) -> Vec<DockerfileDeclaration> {
    static RUN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)^RUN\s+([\s\S]+)$").unwrap());
    let Some(captures) = RUN.captures(&logical.text) else {
        return Vec::new();
    };
    let Some(run) = captures.get(1) else {
        return Vec::new();
    };
    if js_trim_start(run.as_str()).starts_with('[') {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    let Some(shell_offset) = logical.text.find(run.as_str()) else {
        return declarations;
    };
    let shell_offset_utf16 = utf16_index(&logical.text, shell_offset);
    for matched in RUN_INSTALL.captures_iter(run.as_str()) {
        let whole = matched.get(0).unwrap();
        let manager = matched
            .get(1)
            .or_else(|| matched.get(3))
            .map(|m| m.as_str())
            .unwrap_or("");
        let candidate = matched.get(4).map(|m| m.as_str());
        let raw_version = matched
            .get(2)
            .or_else(|| matched.get(5))
            .map(|m| m.as_str());
        let value = raw_version.and_then(literal_version);
        let runtime = match manager {
            "nvm" => Some("nodejs"),
            "pyenv" => Some("python"),
            "sdk" if candidate == Some("java") => Some("java"),
            "asdf" => candidate.and_then(|name| match name {
                "dotnet-core" => Some("dotnet"),
                "golang" => Some("golang"),
                "java" => Some("java"),
                "nodejs" => Some("nodejs"),
                "php" => Some("php"),
                "python" => Some("python"),
                "ruby" => Some("ruby"),
                _ => None,
            }),
            _ => None,
        };
        let (Some(runtime), Some(value)) = (runtime, value) else {
            continue;
        };
        let Some(command_offset_bytes) = whole.as_str().find(manager) else {
            continue;
        };
        let offset = shell_offset_utf16
            + utf16_index(run.as_str(), whole.start())
            + utf16_index(whole.as_str(), command_offset_bytes);
        declarations.push(DockerfileDeclaration::Runtime {
            runtime: runtime.to_owned(),
            value,
            line: line_at(logical, offset),
        });
    }
    declarations
}

fn legacy_instructions(logical: &LogicalLine) -> Vec<DockerfileDeclaration> {
    let Some(captures) = LEGACY_INSTRUCTION.captures(&logical.text) else {
        return Vec::new();
    };
    let instruction = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    let rest = captures.get(2).map(|m| m.as_str()).unwrap_or("");
    if instruction.to_uppercase() == "MAINTAINER" {
        let value = js_trim(rest);
        if value.is_empty() {
            return Vec::new();
        }
        return vec![DockerfileDeclaration::Maintainer {
            value: value.to_owned(),
            line: logical.line,
        }];
    }
    let mut words = js_trim(rest).split_whitespace();
    let Some(key) = words.next() else {
        return Vec::new();
    };
    let value = words.collect::<Vec<_>>().join(" ");
    if key.contains('=') || value.is_empty() {
        return Vec::new();
    }
    vec![DockerfileDeclaration::LegacyEnv {
        key: key.to_owned(),
        value,
        line: logical.line,
    }]
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerfileCopy {
    pub reference: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerfileStage {
    pub name: String,
    pub reference: String,
    pub resolved: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<usize>,
    pub copies: Vec<DockerfileCopy>,
    pub source_labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerfileBuild {
    pub declarations: Vec<DockerfileDeclaration>,
    pub stages: Vec<DockerfileStage>,
}

fn expand_arguments(value: &str, defaults: &HashMap<String, String>) -> String {
    VARIABLE
        .replace_all(value, |captures: &regex::Captures<'_>| {
            let token = captures.get(0).map(|m| m.as_str()).unwrap_or("");
            let key = captures
                .get(1)
                .or_else(|| captures.get(2))
                .map(|m| m.as_str())
                .unwrap_or("");
            defaults
                .get(key)
                .cloned()
                .unwrap_or_else(|| token.to_owned())
        })
        .into_owned()
}

fn read_argument(text: &str, defaults: &mut HashMap<String, String>) {
    let Some(captures) = ARG.captures(text) else {
        return;
    };
    let Some(name) = captures.get(1) else {
        return;
    };
    let Some(raw) = captures.get(2) else {
        return;
    };
    let raw_text = raw.as_str();
    let quoted = (raw_text.len() >= 2
        && matches!(raw_text.as_bytes()[0], b'"' | b'\'')
        && raw_text.ends_with(raw_text.as_bytes()[0] as char)
        && !raw_text[1..raw_text.len() - 1].contains(['"', '\'']))
    .then(|| {
        (
            raw_text.as_bytes()[0] as char,
            &raw_text[1..raw_text.len() - 1],
        )
    });
    let (quote, value) = match quoted {
        Some((quote, value)) => (Some(quote), value),
        None => (None, raw_text),
    };
    if !SAFE_ARG.is_match(value) {
        return;
    }
    let expanded = if quote == Some('\'') {
        value.to_owned()
    } else {
        expand_arguments(value, defaults)
    };
    defaults.insert(name.as_str().to_owned(), expanded);
}

fn start_stage(
    logical: &LogicalLine,
    defaults: &HashMap<String, String>,
    names: &HashMap<String, usize>,
    index: usize,
) -> Option<DockerfileStage> {
    let captures = FROM.captures(&logical.text)?;
    let reference = captures.get(1)?.as_str();
    let resolved = expand_arguments(reference, defaults);
    let parent = names.get(&resolved.to_lowercase()).copied();
    Some(DockerfileStage {
        name: captures
            .get(2)
            .map(|m| m.as_str().to_owned())
            .unwrap_or_else(|| index.to_string()),
        reference: reference.to_owned(),
        resolved,
        line: logical.line,
        parent,
        copies: Vec::new(),
        source_labels: Vec::new(),
    })
}

fn stage_details(
    logical: &LogicalLine,
    stage: &mut DockerfileStage,
    names: &HashMap<String, usize>,
) {
    if let Some(captures) = COPY_FROM.captures(&logical.text) {
        let reference = captures.get(1).unwrap().as_str();
        let dependency = names.get(&reference.to_lowercase()).copied();
        stage.copies.push(DockerfileCopy {
            reference: reference.to_owned(),
            line: logical.line,
            stage: dependency,
        });
    }
    let Some(labels) = LABEL
        .captures(&logical.text)
        .and_then(|captures| captures.get(1))
    else {
        return;
    };
    for matched in LABEL_ASSIGNMENT.captures_iter(labels.as_str()) {
        if matched.get(1).map(|m| m.as_str()) != Some("org.opencontainers.image.source") {
            continue;
        }
        let source = matched
            .get(2)
            .or_else(|| matched.get(3))
            .or_else(|| matched.get(4))
            .map(|m| m.as_str());
        if let Some(source) = source
            && !source.is_empty()
            && !is_interpolated(source).unwrap_or(false)
        {
            stage.source_labels.push(source.to_owned());
        }
    }
}

fn add_stage_declaration(stage: &DockerfileStage, declarations: &mut Vec<DockerfileDeclaration>) {
    if stage.parent.is_some() || stage.resolved.eq_ignore_ascii_case("scratch") {
        return;
    }
    if is_interpolated(&stage.resolved).unwrap_or(false) {
        declarations.push(DockerfileDeclaration::Dynamic {
            value: stage.reference.clone(),
            line: stage.line,
        });
    } else if parse_image_reference(&stage.resolved)
        .ok()
        .flatten()
        .is_some()
    {
        declarations.push(DockerfileDeclaration::Image {
            value: stage.resolved.clone(),
            line: stage.line,
        });
    }
}

/// Parse instructions and the exact stage dependencies using the same bounded logical lines.
pub fn parse_dockerfile_build(contents: &str, resolve_defaults: bool) -> DockerfileBuild {
    let mut declarations = Vec::new();
    let mut stages: Vec<DockerfileStage> = Vec::new();
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return DockerfileBuild {
            declarations,
            stages,
        };
    }
    let mut defaults = HashMap::new();
    let mut names: HashMap<String, usize> = HashMap::new();
    for logical in logical_lines(contents) {
        declarations.extend(runtime_pins(&logical));
        declarations.extend(legacy_instructions(&logical));
        let current_none = stages.is_empty();
        if resolve_defaults && current_none {
            read_argument(&logical.text, &mut defaults);
        }
        if let Some(stage) = start_stage(&logical, &defaults, &names, stages.len()) {
            add_stage_declaration(&stage, &mut declarations);
            let index = stages.len();
            names.insert(index.to_string(), index);
            names.insert(stage.name.to_lowercase(), index);
            stages.push(stage);
        } else if let Some(current) = stages.last_mut() {
            stage_details(&logical, current, &names);
        }
    }
    DockerfileBuild {
        declarations,
        stages,
    }
}

/// Parse `FROM`, supported `RUN`, and deprecated syntax instructions without I/O.
pub fn parse_dockerfile(contents: &str) -> Vec<DockerfileDeclaration> {
    parse_dockerfile_build(contents, false).declarations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stages_and_heredocs() {
        let build = parse_dockerfile_build(
            "FROM node:18 AS build\nRUN <<-'SCRIPT'\nFROM debian:buster AS false_stage\n\tSCRIPT\nFROM scratch AS final\nCOPY --from=build /app /app\n",
            true,
        );
        assert_eq!(
            build
                .stages
                .iter()
                .map(|stage| (stage.name.as_str(), stage.line))
                .collect::<Vec<_>>(),
            vec![("build", 1), ("final", 5)]
        );
        assert_eq!(build.stages[1].copies[0].stage, Some(0));
    }
}

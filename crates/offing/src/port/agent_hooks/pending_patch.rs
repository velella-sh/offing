//! Port of `src/agent-hooks/pending-patch.ts`.

use crate::port::offing_error::js_trim_start;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePatch {
    pub path: String,
    pub add: bool,
    pub body: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    pub anchor: String,
    pub old: Vec<String>,
    pub next: Vec<String>,
    pub end: bool,
}

/// JavaScript `String.prototype.split(/\r?\n/)`, including the trailing empty segment.
pub fn split_lines(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            let mut end = index;
            if end > start && bytes[end - 1] == b'\r' {
                end -= 1;
            }
            lines.push(text[start..end].to_string());
            start = index + 1;
        }
    }
    lines.push(text[start..].to_string());
    lines
}

fn header(line: &str) -> Option<(&'static str, &str)> {
    for (kind, prefix) in [
        ("Add", "*** Add File: "),
        ("Update", "*** Update File: "),
        ("Delete", "*** Delete File: "),
    ] {
        if let Some(rest) = line.strip_prefix(prefix)
            && !rest.is_empty()
        {
            return Some((kind, rest));
        }
    }
    None
}

/// Read Codex file sections without invoking a patch tool or touching the working tree.
pub fn pending_patches(command: &str) -> Vec<FilePatch> {
    let mut lines = split_lines(command);
    if lines.last().map(String::as_str) == Some("") {
        lines.pop();
    }
    if lines.first().map(String::as_str) != Some("*** Begin Patch") {
        return Vec::new();
    }
    lines.remove(0);
    if lines.pop().map(|line| line == "*** End Patch") != Some(true) {
        return Vec::new();
    }
    let mut patches: Vec<FilePatch> = Vec::new();
    let mut current: Option<usize> = None;
    for line in lines {
        if let Some((kind, path)) = header(&line) {
            if kind == "Delete" {
                current = None;
            } else {
                patches.push(FilePatch {
                    path: path.to_string(),
                    add: kind == "Add",
                    body: Vec::new(),
                    move_to: None,
                });
                current = Some(patches.len() - 1);
            }
        } else if let Some(index) = current {
            if let Some(rest) = line.strip_prefix("*** Move to: ") {
                patches[index].move_to = Some(rest.to_string());
            } else {
                patches[index].body.push(line);
            }
        }
    }
    patches
}

pub fn find_sequence(lines: &[String], expected: &[String], start: i64) -> i64 {
    let upper = lines.len() as i64 - expected.len() as i64;
    let mut index = start;
    while index <= upper {
        let matches = expected.iter().enumerate().all(|(offset, line)| {
            let position = index + offset as i64;
            position >= 0
                && lines
                    .get(position as usize)
                    .is_some_and(|candidate| candidate == line)
        });
        if matches {
            return index;
        }
        index += 1;
    }
    -1
}

pub fn read_hunks(body: &[String]) -> Option<Vec<Hunk>> {
    let mut hunks = Vec::new();
    let mut hunk = Hunk {
        anchor: String::new(),
        old: Vec::new(),
        next: Vec::new(),
        end: false,
    };
    for line in body {
        let marker = line.chars().next();
        if let Some(rest) = line.strip_prefix("@@") {
            if !hunk.old.is_empty() || !hunk.next.is_empty() {
                hunks.push(hunk);
            }
            hunk = Hunk {
                anchor: js_trim_start(rest).to_string(),
                old: Vec::new(),
                next: Vec::new(),
                end: false,
            };
        } else if line == "*** End of File" {
            hunk.end = true;
        } else if matches!(marker, Some(' ' | '+' | '-')) {
            let rest = line[1..].to_string();
            if marker != Some('+') {
                hunk.old.push(rest.clone());
            }
            if marker != Some('-') {
                hunk.next.push(rest);
            }
        } else {
            return None;
        }
    }
    if !hunk.old.is_empty() || !hunk.next.is_empty() {
        hunks.push(hunk);
    }
    Some(hunks)
}

fn index_of_line(lines: &[String], expected: &str, from: i64) -> i64 {
    let start = if from < 0 {
        (lines.len() as i64 + from).max(0)
    } else {
        from
    };
    let mut index = start;
    while index < lines.len() as i64 {
        if lines[index as usize] == expected {
            return index;
        }
        index += 1;
    }
    -1
}

pub fn preview_patch(patch: &FilePatch, original: &str) -> Option<String> {
    if patch.add {
        if !patch.body.iter().all(|line| line.starts_with('+')) {
            return None;
        }
        let content = patch
            .body
            .iter()
            .map(|line| &line[1..])
            .collect::<Vec<_>>()
            .join("\n");
        return Some(format!("{content}\n"));
    }
    let hunks = read_hunks(&patch.body)?;
    let mut lines = split_lines(original);
    if lines.last().map(String::as_str) == Some("") {
        lines.pop();
    }
    let mut result: Vec<String> = Vec::new();
    let mut start: i64 = 0;
    for hunk in hunks {
        let anchor = if !hunk.anchor.is_empty() {
            index_of_line(&lines, &hunk.anchor, start) + 1
        } else {
            start
        };
        if !hunk.anchor.is_empty() && anchor == 0 {
            return None;
        }
        let search_start = if hunk.end {
            anchor.max(lines.len() as i64 - hunk.old.len() as i64)
        } else {
            anchor
        };
        let at = find_sequence(&lines, &hunk.old, search_start);
        if at < 0 {
            return None;
        }
        let start_index = start.max(0) as usize;
        let at_index = at as usize;
        for index in start_index..at_index {
            result.push(lines.get(index).cloned().unwrap_or_default());
        }
        result.extend(hunk.next.iter().cloned());
        start = at + hunk.old.len() as i64;
    }
    let tail = start.max(0) as usize;
    if tail < lines.len() {
        result.extend(lines[tail..].iter().cloned());
    }
    Some(format!("{}\n", result.join("\n")))
}

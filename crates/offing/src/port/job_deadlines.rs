//! Port of `src/job-deadlines.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::detectors::github_actions::find_workflow_files;
use crate::port::detectors::github_actions_matrix::{
    key_text, map_get, parse_document, scalar_key_text,
};
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::types::{
    Finding, JobDeadline, JobDeadlineCause, JobDeadlineState, ScanResult, Severity,
};

const MAXIMUM_WORKFLOW_BYTES: usize = 1_000_000;

struct WorkflowJob {
    id: String,
    line: usize,
    first: usize,
    last: usize,
    named: Vec<usize>,
}

impl WorkflowJob {
    fn owns(&self, line: Option<f64>) -> bool {
        let Some(line) = line else {
            return false;
        };
        if line.fract() != 0.0 || line < 1.0 {
            return false;
        }
        let line = line as usize;
        (line >= self.first && line <= self.last) || self.named.contains(&line)
    }
}

fn leading_spaces(text: &str) -> usize {
    text.chars().take_while(|ch| *ch == ' ').count()
}

fn escaped_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

fn word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn contains_env(source: &str, name: &str) -> bool {
    let needle = format!("env.{name}");
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index].1 == 'e' && source[chars[index].0..].starts_with(&needle) {
            let start = chars[index].0;
            let before = source[..start].chars().next_back();
            let after_index = start + needle.len();
            let after = source[after_index..].chars().next();
            if before.is_none_or(|ch| !word_char(ch))
                && after.is_none_or(|ch| !word_char(ch) && ch != '-')
            {
                return true;
            }
        }
        index += 1;
    }
    false
}

fn workflow_jobs(contents: &str) -> Vec<WorkflowJob> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(jobs) = map_get(&document.contents, "jobs") else {
        return Vec::new();
    };
    if !jobs.is_map() {
        return Vec::new();
    }
    let env = map_get(&document.contents, "env");
    let mut shared: Vec<(String, usize)> = Vec::new();
    if let Some(env) = env
        && env.is_map()
    {
        for entry in env.map_entries().unwrap_or(&[]) {
            if let Some(scalar) = entry.key.scalar()
                && entry.value.scalar().is_some()
            {
                let name = scalar_key_text(&scalar.value);
                shared.push((name, entry.value.line));
            }
        }
    }
    let lines: Vec<&str> = contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let entries = jobs.map_entries().unwrap_or(&[]);
    let mut result = Vec::new();
    for (position, entry) in entries.iter().enumerate() {
        let Some(key_scalar) = entry.key.scalar() else {
            continue;
        };
        if !entry.value.is_map() {
            continue;
        }
        let id = key_scalar.value.as_js_string();
        let first = entry.key.line;
        let key_line = lines.get(first.saturating_sub(1)).copied().unwrap_or("");
        let key_indent = leading_spaces(key_line);
        let mut last = entries
            .get(position + 1)
            .map(|next| next.key.line.saturating_sub(1))
            .unwrap_or(lines.len());
        while last > first {
            let text = lines.get(last - 1).copied().unwrap_or("");
            let trimmed = text.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || leading_spaces(text) <= key_indent
            {
                last -= 1;
            } else {
                break;
            }
        }
        if last < first {
            last = first;
        }
        let source = lines[first.saturating_sub(1)..last.min(lines.len())].join("\n");
        let _ = escaped_name(&id);
        let named: Vec<usize> = shared
            .iter()
            .filter(|(name, _)| contains_env(&source, name))
            .map(|(_, line)| *line)
            .collect();
        result.push(WorkflowJob {
            id,
            line: first,
            first,
            last,
            named,
        });
    }
    result
}

fn severity_index(severity: Severity) -> usize {
    match severity {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

static MATRIX_NOTE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r" \(matrix: (.+?)\)(?=\.|$)").unwrap());

fn judge_job(
    path: &str,
    job: &WorkflowJob,
    result: &ScanResult,
    today: &str,
) -> CoreResult<JobDeadline> {
    let here_findings: Vec<&Finding> = result
        .findings
        .iter()
        .filter(|finding| finding.location.path == path && job.owns(finding.location.line))
        .collect();
    let mut dated: Vec<&Finding> = here_findings
        .iter()
        .copied()
        .filter(|finding| finding.deadline.is_some())
        .collect();
    dated.sort_by(|left, right| {
        let left_deadline = left.deadline.as_deref().unwrap_or("");
        let right_deadline = right.deadline.as_deref().unwrap_or("");
        locale_compare(left_deadline, right_deadline)
            .then_with(|| severity_index(left.severity).cmp(&severity_index(right.severity)))
            .then_with(|| locale_compare(&left.rule_id, &right.rule_id))
            .then_with(|| {
                (left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0))
                    .partial_cmp(&0.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    let base = (path, job.id.clone(), job.line as f64);
    let Some(first) = dated.first().copied() else {
        let skipped = result.unclassified.as_ref().and_then(|summary| {
            summary.references.iter().find(|reference| {
                reference.location.path == path && job.owns(reference.location.line)
            })
        });
        let reason = match skipped {
            Some(skipped) => format!("Not judged: {}.", skipped.reason),
            None => "No finding with an end date.".to_owned(),
        };
        return Ok(JobDeadline {
            path: base.0.to_owned(),
            job: base.1,
            line: base.2,
            state: JobDeadlineState::Undated,
            date: None,
            reason,
            source: None,
            cause: None,
        });
    };
    let deadline = first.deadline.clone().unwrap_or_default();
    let matrix = MATRIX_NOTE
        .captures(&first.summary)
        .ok()
        .flatten()
        .and_then(|captures| captures.get(1).map(|m| m.as_str().to_owned()));
    let source = first.sources.first().map(|source| source.url.clone());
    let state = if deadline.as_str() <= today {
        JobDeadlineState::Broken
    } else {
        JobDeadlineState::Dated
    };
    Ok(JobDeadline {
        path: base.0.to_owned(),
        job: base.1,
        line: base.2,
        state,
        date: Some(deadline),
        reason: first.title.clone(),
        source,
        cause: Some(JobDeadlineCause {
            finding_id: first.id.clone(),
            rule_id: first.rule_id.clone(),
            line: first.location.line.unwrap_or(job.line as f64),
            matrix,
        }),
    })
}

fn state_order(state: JobDeadlineState) -> usize {
    match state {
        JobDeadlineState::Broken => 0,
        JobDeadlineState::Dated => 1,
        JobDeadlineState::Undated => 2,
    }
}

/// When each GitHub Actions job in the scanned repository breaks, and why.
pub fn with_job_deadlines(mut result: ScanResult) -> CoreResult<ScanResult> {
    if result.selection.is_some() {
        return Ok(result);
    }
    let today = result
        .as_of
        .clone()
        .unwrap_or_else(|| result.scanned_at.chars().take(10).collect());
    let mut jobs = Vec::new();
    for file in find_workflow_files(&result.root)? {
        let bytes =
            std::fs::read(&file).map_err(|error| JsError::new("Error", error.to_string()))?;
        let contents = String::from_utf8_lossy(&bytes);
        if contents.len() > MAXIMUM_WORKFLOW_BYTES {
            continue;
        }
        let path = relative_posix(&result.root, &file)?;
        for job in workflow_jobs(&contents) {
            jobs.push(judge_job(&path, &job, &result, &today)?);
        }
    }
    if jobs.is_empty() {
        return Ok(result);
    }
    jobs.sort_by(|left, right| {
        state_order(left.state)
            .cmp(&state_order(right.state))
            .then_with(|| {
                locale_compare(
                    left.date.as_deref().unwrap_or(""),
                    right.date.as_deref().unwrap_or(""),
                )
            })
            .then_with(|| locale_compare(&left.path, &right.path))
            .then_with(|| {
                (left.line - right.line)
                    .partial_cmp(&0.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    result.jobs = Some(jobs);
    let _ = Value::Null;
    let _ = JsError::error("");
    Ok(result)
}

#[allow(dead_code)]
fn _text(key: &crate::port::detectors::github_actions_matrix::Node) -> String {
    key_text(key)
}

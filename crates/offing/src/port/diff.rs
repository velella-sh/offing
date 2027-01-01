//! Port of `src/diff.ts`.

use std::io::Write;
use std::process::{Command, Stdio};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::baseline::finding_fingerprint;
use crate::port::collation::locale_compare;
use crate::port::engine::detect::EngineDetector;
use crate::port::engine::index::scan_repository;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::types::{Finding, ScanFileSystem};

const MAX_ARCHIVE_BYTES: usize = 1024 * 1024 * 1024;

pub fn diff_error(message: impl Into<String>) -> JsError {
    JsError::new("DiffError", message).with_code("invalid-argument")
}

/// What a change did to the findings: added, removed, and left alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub schema_version: String,
    pub base: String,
    pub head: String,
    pub introduced: Vec<Finding>,
    pub fixed: Vec<Finding>,
    pub unchanged: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComparedFindings {
    pub introduced: Vec<Finding>,
    pub fixed: Vec<Finding>,
    pub unchanged: usize,
}

/// Splits `<base>..<head>`. Three dots and empty sides are refused.
pub fn parse_range(range: &str) -> CoreResult<(String, String)> {
    let parts: Vec<&str> = range.split("..").collect();
    if parts.len() != 2 {
        return Err(diff_error(format!(
            "\"{range}\" is not a range. Use <base>..<head>, for example main..HEAD."
        )));
    }
    let (base, head) = (parts[0], parts[1]);
    if base.is_empty() || head.is_empty() || head.starts_with('.') || base.ends_with('.') {
        return Err(diff_error(format!(
            "\"{range}\" is not a range. Use <base>..<head>, for example main..HEAD."
        )));
    }
    Ok((base.to_owned(), head.to_owned()))
}

/// Reads stderr from a child_process-like failure value.
pub fn stderr_message(error: Option<&Value>) -> Option<String> {
    let error = error?;
    let stderr = error.as_object()?.get("stderr")?;
    let text = match stderr {
        Value::String(text) => text.clone(),
        Value::Array(bytes) => {
            let data: Vec<u8> = bytes
                .iter()
                .filter_map(|byte| byte.as_u64().map(|byte| byte as u8))
                .collect();
            String::from_utf8_lossy(&data).into_owned()
        }
        Value::Object(map) => map.get("data").and_then(Value::as_array).map(|bytes| {
            let data: Vec<u8> = bytes
                .iter()
                .filter_map(|byte| byte.as_u64().map(|byte| byte as u8))
                .collect();
            String::from_utf8_lossy(&data).into_owned()
        })?,
        _ => return None,
    };
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn git_stderr_message(stderr: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stderr);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Runs `git` in `root` from objects alone; throws DiffError on failure.
pub fn git(
    root: &str,
    args: &[&str],
    input: Option<&[u8]>,
    max_buffer: usize,
) -> CoreResult<Vec<u8>> {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(root)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(_) => {
            let first = args.first().copied().unwrap_or("");
            return Err(diff_error(format!("git {first} failed.")));
        }
    };
    if let Some(data) = input
        && let Some(mut stdin) = child.stdin.take()
    {
        let _ = stdin.write_all(data);
    }
    let output = child
        .wait_with_output()
        .map_err(|_| diff_error("git failed."))?;
    if !output.status.success() {
        let message = git_stderr_message(&output.stderr).unwrap_or_else(|| {
            let first = args.first().copied().unwrap_or("");
            format!("git {first} failed.")
        });
        return Err(diff_error(message));
    }
    if output.stdout.len() > max_buffer {
        let first = args.first().copied().unwrap_or("");
        return Err(diff_error(format!("git {first} failed.")));
    }
    Ok(output.stdout)
}

/// Writes a ref's tree into `directory` from git objects alone.
pub fn export_ref(
    root: &str,
    reference: &str,
    directory: &str,
    paths: Option<&[String]>,
) -> CoreResult<()> {
    if reference.starts_with('-') {
        return Err(diff_error(format!("\"{reference}\" is not a valid ref.")));
    }
    if paths.is_some_and(|paths| paths.is_empty()) {
        return Ok(());
    }
    let only: Vec<String> = paths
        .unwrap_or(&[])
        .iter()
        .map(|path| format!(":(literal){path}"))
        .collect();
    let mut args: Vec<&str> = vec!["archive", "--format=tar", reference, "--"];
    for path in &only {
        args.push(path);
    }
    let archive = git(root, &args, None, MAX_ARCHIVE_BYTES)?;
    let mut command = Command::new("tar");
    command
        .args(["-x", "-f", "-"])
        .current_dir(directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|_| diff_error(format!("Cannot unpack {reference}: tar failed.")))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(&archive);
    }
    let output = child
        .wait_with_output()
        .map_err(|_| diff_error(format!("Cannot unpack {reference}: tar failed.")))?;
    if !output.status.success() {
        let detail = git_stderr_message(&output.stderr).unwrap_or_else(|| "tar failed".to_owned());
        return Err(diff_error(format!("Cannot unpack {reference}: {detail}.")));
    }
    Ok(())
}

/// Scans one ref from a temporary archive and removes the archive afterwards.
pub fn scan_ref(
    root: &str,
    reference: &str,
    detectors: &[&dyn EngineDetector],
) -> CoreResult<Vec<Finding>> {
    let directory = NodeFileSystem
        .make_temporary_directory("offing-diff-")
        .map_err(|error| JsError::error(error.to_string()))?;
    let result = (|| -> CoreResult<Vec<Finding>> {
        export_ref(root, reference, &directory, None)?;
        Ok(scan_repository(&directory, detectors, None)?.findings)
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

fn by_fingerprint(findings: &[Finding]) -> CoreResult<IndexMap<String, Vec<Finding>>> {
    let mut groups: IndexMap<String, Vec<Finding>> = IndexMap::new();
    for finding in findings {
        let key = finding_fingerprint(finding)?;
        groups.entry(key).or_default().push(finding.clone());
    }
    Ok(groups)
}

/// Compares findings by fingerprint, so a finding that only moved is not new.
pub fn compare_findings(base: &[Finding], head: &[Finding]) -> CoreResult<ComparedFindings> {
    let before = by_fingerprint(base)?;
    let after = by_fingerprint(head)?;
    let mut introduced = Vec::new();
    let mut fixed = Vec::new();
    let mut unchanged = 0usize;
    for (key, findings) in &after {
        let kept = findings.len().min(before.get(key).map_or(0, Vec::len));
        unchanged += kept;
        introduced.extend(findings[kept..].iter().cloned());
    }
    for (key, findings) in &before {
        let kept = findings.len().min(after.get(key).map_or(0, Vec::len));
        fixed.extend(findings[kept..].iter().cloned());
    }
    introduced.sort_by(|left, right| locale_compare(&left.id, &right.id));
    fixed.sort_by(|left, right| locale_compare(&left.id, &right.id));
    Ok(ComparedFindings {
        introduced,
        fixed,
        unchanged,
    })
}

/// Scans `base` and `head` of the repository at `root` from git objects.
pub fn diff_refs(
    root: &str,
    range: &str,
    detectors: &[&dyn EngineDetector],
) -> CoreResult<DiffResult> {
    let (base, head) = parse_range(range)?;
    git(
        root,
        &["rev-parse", "--is-inside-work-tree"],
        None,
        MAX_ARCHIVE_BYTES,
    )?;
    let base_findings = scan_ref(root, &base, detectors)?;
    let head_findings = scan_ref(root, &head, detectors)?;
    let compared = compare_findings(&base_findings, &head_findings)?;
    Ok(DiffResult {
        schema_version: "offing.diff.v1".to_owned(),
        base,
        head,
        introduced: compared.introduced,
        fixed: compared.fixed,
        unchanged: compared.unchanged,
    })
}

fn severity_text(severity: &crate::types::Severity) -> String {
    serde_json::to_value(severity)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

pub fn render_diff_text(result: &DiffResult) -> String {
    let mut lines = vec![
        format!("Offing diff {}..{}", result.base, result.head),
        format!(
            "Introduced: {}  Fixed: {}  Unchanged: {}",
            result.introduced.len(),
            result.fixed.len(),
            result.unchanged
        ),
    ];
    let mut push_section = |title: &str, findings: &[Finding]| {
        if findings.is_empty() {
            return;
        }
        lines.push(String::new());
        lines.push(format!("{title}:"));
        for finding in findings {
            let suffix = match finding.location.line {
                Some(line) => format!(":{}", js_number(line)),
                None => String::new(),
            };
            lines.push(format!(
                "  [{}] {} ({}{suffix})",
                severity_text(&finding.severity),
                finding.summary,
                finding.location.path
            ));
        }
    };
    push_section("Introduced", &result.introduced);
    push_section("Fixed", &result.fixed);
    lines.join("\n")
}

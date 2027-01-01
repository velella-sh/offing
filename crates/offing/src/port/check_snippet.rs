//! Port of `src/check-snippet.ts`.

use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::port::engine::resolve::sort_findings;
use crate::port::fix_hint::with_fix_hints;
use crate::port::offing_error::{PortError, PortResult};
use crate::port::required::{CoreResult, JsError, js_trim, required};
use crate::port::snippet_runtime::SnippetProjectFile;
use crate::types::{Finding, ScanResult};

pub const CHECK_SNIPPET_SCHEMA_VERSION: &str = "offing.check-snippet.v1";
pub const MAX_SNIPPET_PATH_LENGTH: usize = 256;
pub const MAX_SNIPPET_CONTENT_BYTES: usize = 1_000_000;
pub const NO_FINDINGS_MESSAGE: &str =
    "No lifecycle findings in this snippet. Offing only checks what its rules cover.";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnippetInput {
    pub path: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<SnippetProjectFile>,
}

/// ```typescript
/// new(message: string)
/// ```
pub fn snippet_input_error_new(message: &str) -> PortError {
    PortError::named("SnippetInputError", "invalid-argument", message)
}

/// ```typescript
/// snippetInputProblem(path: string, content: string): string | undefined
/// ```
pub fn snippet_input_problem(path: &str, content: &str) -> Option<String> {
    if path.is_empty() {
        return Some("path must be a non-empty repository-relative path.".into());
    }
    let bytes = path.as_bytes();
    let drive_absolute = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\');
    if path.starts_with('/') || path.starts_with('\\') || drive_absolute {
        return Some(format!(
            "path must be relative to the repository root, not absolute: {path}"
        ));
    }
    if path.split(['/', '\\']).any(|segment| segment == "..") {
        return Some(format!("path must stay inside the repository: {path}"));
    }
    if path.encode_utf16().count() > MAX_SNIPPET_PATH_LENGTH {
        return Some(format!(
            "path is longer than {MAX_SNIPPET_PATH_LENGTH} characters."
        ));
    }
    if content.len() > MAX_SNIPPET_CONTENT_BYTES {
        return Some(format!(
            "content is larger than {MAX_SNIPPET_CONTENT_BYTES} bytes."
        ));
    }
    None
}

fn utf16_slice(text: &str, length: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take(length).collect();
    String::from_utf16_lossy(&units)
}

/// ```typescript
/// describeFindings(findings: readonly Finding[], content: string): SnippetFinding[]
/// ```
pub fn describe_findings(findings: &[Finding], content: &str) -> CoreResult<Vec<Value>> {
    let lines: Vec<&str> = content
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let sorted = sort_findings(findings)?;
    let mut described = Vec::new();
    for finding in sorted {
        let line = finding.location.line.unwrap_or(1.0);
        let index = line - 1.0;
        let code = if index >= 0.0 && (index as usize) < lines.len() {
            utf16_slice(js_trim(lines[index as usize]), 240)
        } else {
            String::new()
        };
        let mut value =
            serde_json::to_value(&finding).map_err(|error| JsError::error(error.to_string()))?;
        let source = required(finding.sources.first().cloned(), "finding evidence")?;
        if let Some(object) = value.as_object_mut() {
            object.insert("code".into(), Value::String(code));
            object.insert(
                "replacement".into(),
                finding
                    .replacement
                    .clone()
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            );
            object.insert(
                "source".into(),
                serde_json::to_value(source).map_err(|error| JsError::error(error.to_string()))?,
            );
        }
        described.push(value);
    }
    Ok(described)
}

fn from_js(error: JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn private_temp_dir(prefix: &str) -> std::io::Result<std::path::PathBuf> {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_usize(NEXT.fetch_add(1, Ordering::Relaxed));
        hasher.write_u32(std::process::id());
        let path = std::env::temp_dir().join(format!("{prefix}-{:016x}", hasher.finish()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

struct TempRoot {
    path: std::path::PathBuf,
}

impl TempRoot {
    fn new() -> Self {
        let path = private_temp_dir("offing-snippet").expect("create snippet temp directory");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// The scan boundary injected while `src/detectors/index.ts` belongs to another package.
pub type SnippetScan<'a> = &'a dyn Fn(&str) -> CoreResult<ScanResult>;

/// ```typescript
/// checkSnippet(input: SnippetInput, options: { scan?: typeof scanRepository } = {}): Promise<SnippetCheck>
/// ```
pub fn check_snippet(input: &SnippetInput, scan: Option<SnippetScan<'_>>) -> PortResult<Value> {
    let SnippetInput {
        path,
        content,
        project,
    } = input;
    if let Some(problem) = snippet_input_problem(path, content) {
        return Err(snippet_input_error_new(&problem));
    }
    if let Some(project) = project
        && let Some(problem) = snippet_input_problem(&project.path, &project.content)
    {
        return Err(snippet_input_error_new(&format!(
            "Invalid project file: {problem}"
        )));
    }
    let Some(scan) = scan else {
        return Err(PortError::plain(
            "deferred: src/detectors/index.ts builtInDetectors is not wired yet",
        ));
    };
    let root = TempRoot::new();
    let target = root.path.join(path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| PortError::plain(error.to_string()))?;
    }
    std::fs::write(&target, content).map_err(|error| PortError::plain(error.to_string()))?;
    let directory = root.path.to_string_lossy().into_owned();
    let result = scan(&directory).map_err(from_js)?;
    // The injected scan stands for `options.scan`, where TypeScript skips symbol findings.
    let symbols: Vec<Finding> = Vec::new();
    let mut combined = result.findings;
    combined.extend(symbols);
    let described = describe_findings(&combined, content).map_err(from_js)?;
    let findings = with_fix_hints(&described, true)?;
    let count = findings.len();
    let message = if count == 0 {
        NO_FINDINGS_MESSAGE.to_owned()
    } else {
        format!(
            "{count} lifecycle finding{} in this snippet.",
            if count == 1 { "" } else { "s" }
        )
    };
    let mut output = Map::new();
    output.insert(
        "schemaVersion".into(),
        Value::String(CHECK_SNIPPET_SCHEMA_VERSION.into()),
    );
    output.insert("path".into(), Value::String(path.clone()));
    output.insert("findings".into(), Value::Array(findings));
    output.insert("message".into(), Value::String(message));
    Ok(Value::Object(output))
}

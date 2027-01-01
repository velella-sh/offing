//! Port of `src/prompt-segment.ts`.

use crate::port::agent_memory::events::parse_js_time_ms;
use crate::port::agent_memory::store::process_env_json;
use crate::port::cache_paths::{
    default_scan_cache_directory, detector_manifest_directory, scan_manifest_file,
};
use crate::port::offing_error::{PortError, PortResult, js_join, js_json_parse, js_resolve};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub const DEFAULT_PROMPT_SYMBOL: &str = "⏳";
/// A cache older than this is treated as stale, even when no file changed since.
pub const PROMPT_MAX_AGE_MS: i64 = 7 * 24 * 60 * 60 * 1000;
pub const PROMPT_USAGE: &str = "Usage: offing prompt [path] [--format <text|json>] [--symbol <s>]";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptArguments {
    pub path: String,
    pub format: String,
    pub symbol: String,
}

#[derive(Clone, Debug)]
pub struct PromptOptions {
    pub path: String,
    pub format: String,
    pub symbol: String,
    /// Scan cache directory; defaults to the one `scan` writes to.
    pub cache_directory: Option<String>,
    /// The current time in epoch milliseconds, for the age check.
    pub now: Option<i64>,
}

impl PromptOptions {
    pub fn new(
        path: impl Into<String>,
        format: impl Into<String>,
        symbol: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            format: format.into(),
            symbol: symbol.into(),
            cache_directory: None,
            now: None,
        }
    }
}

/// What the cache says about a repository: the finding counts the segment shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptSummary {
    pub total: usize,
    /// High and critical findings.
    pub urgent: usize,
    /// The number the text segment shows.
    pub count: usize,
}

/// Parses the arguments after `prompt`; returns a message when they do not fit.
pub fn parse_prompt_arguments(args: &[String]) -> Result<PromptArguments, String> {
    let mut operands: Vec<String> = Vec::new();
    let mut format = "text".to_owned();
    let mut symbol = DEFAULT_PROMPT_SYMBOL.to_owned();
    let mut index = 0usize;
    while index < args.len() {
        let argument = args.get(index).map(String::as_str).unwrap_or("");
        if argument == "--format" || argument == "--symbol" {
            let Some(value) = args.get(index + 1) else {
                return Err(format!("{argument} needs a value."));
            };
            index += 1;
            if argument == "--symbol" {
                symbol = value.clone();
            } else if value == "text" || value == "json" {
                format = value.clone();
            } else {
                return Err("--format must be text or json.".to_owned());
            }
        } else if argument.starts_with('-') {
            return Err(format!("Unknown option: {argument}"));
        } else {
            operands.push(argument.to_owned());
        }
        index += 1;
    }
    if operands.len() > 1 {
        return Err("Pass at most one path.".to_owned());
    }
    let path = js_resolve(&[operands.first().map(String::as_str).unwrap_or(".")]);
    Ok(PromptArguments {
        path,
        format,
        symbol,
    })
}

pub fn read_json(file: &str) -> PortResult<Value> {
    let bytes = fs::read(file).map_err(|error| {
        PortError::plain(format!(
            "ENOENT: no such file or directory, open '{file}': {error}"
        ))
    })?;
    let text = String::from_utf8_lossy(&bytes);
    js_json_parse(&text)
}

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

#[derive(Clone, Debug, Default)]
pub struct CachedManifest {
    pub files: Vec<String>,
    pub findings: Vec<(String, String)>,
}

/// A detector manifest from the cache; anything malformed reads as no findings and no files.
pub fn to_manifest(value: &Value) -> CachedManifest {
    let files = value
        .get("files")
        .and_then(Value::as_array)
        .map(|files| {
            files
                .iter()
                .filter(|file| is_record(file))
                .filter_map(|file| file.get("path").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let findings = value
        .get("findings")
        .and_then(Value::as_array)
        .map(|findings| {
            findings
                .iter()
                .filter(|finding| is_record(finding))
                .filter_map(|finding| {
                    let id = finding.get("id").and_then(Value::as_str)?;
                    let severity = finding.get("severity").and_then(Value::as_str)?;
                    Some((id.to_owned(), severity.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default();
    CachedManifest { files, findings }
}

/// The nearest ancestor of `start` (itself included) that holds a `.git` entry.
pub fn git_root(start: &str) -> Option<String> {
    let mut current = start.to_owned();
    loop {
        if Path::new(&js_join(&[&current, ".git"])).exists() {
            return Some(current);
        }
        let parent = Path::new(&current)
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned());
        match parent {
            Some(parent) if parent != current && !parent.is_empty() => current = parent,
            _ => return None,
        }
    }
}

fn mtime_ms(path: &str) -> Option<f64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    Some(
        modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs_f64() * 1000.0)
            .unwrap_or_else(|error| -(error.duration().as_secs_f64() * 1000.0)),
    )
}

/// True when a file the scan read changed after it, or disappeared.
pub fn changed_since(root: &str, manifests: &[CachedManifest], scanned_at_ms: f64) -> bool {
    for manifest in manifests {
        for file in &manifest.files {
            let path = js_join(&[root, file]);
            match mtime_ms(&path) {
                Some(modified) if modified > scanned_at_ms => return true,
                Some(_) => {}
                None => return true,
            }
        }
    }
    false
}

/// The fresh cached summary for exactly `root`, or undefined when there is no cache or it is stale.
pub fn summary_for_root(
    root: &str,
    directory: &str,
    now_ms: i64,
) -> PortResult<Option<PromptSummary>> {
    let scan_file =
        scan_manifest_file(directory, root).map_err(|error| PortError::plain(error.message))?;
    let scan = read_json(&scan_file)?;
    if !is_record(&scan)
        || scan.get("root").and_then(Value::as_str) != Some(root)
        || scan.get("scannedAt").and_then(Value::as_str).is_none()
    {
        return Ok(None);
    }
    let scanned_at = scan.get("scannedAt").and_then(Value::as_str).unwrap_or("");
    let Some(scanned_at_ms) = parse_js_time_ms(scanned_at) else {
        return Ok(None);
    };
    if now_ms.saturating_sub(scanned_at_ms) > PROMPT_MAX_AGE_MS {
        return Ok(None);
    }
    let manifest_directory = detector_manifest_directory(directory, root)
        .map_err(|error| PortError::plain(error.message))?;
    let entries = fs::read_dir(&manifest_directory).map_err(|error| {
        crate::port::offing_error::node_fs_error(&error, "scandir", &manifest_directory)
    })?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let mut manifests = Vec::with_capacity(names.len());
    for name in names {
        let manifest_file = js_join(&[&manifest_directory, &name]);
        manifests.push(to_manifest(&read_json(&manifest_file)?));
    }
    if changed_since(root, &manifests, scanned_at_ms as f64) {
        return Ok(None);
    }
    let mut severities: HashMap<String, String> = HashMap::new();
    for manifest in &manifests {
        for (id, severity) in &manifest.findings {
            severities.insert(id.clone(), severity.clone());
        }
    }
    let total = severities.len();
    let urgent = severities
        .values()
        .filter(|severity| severity.as_str() == "high" || severity.as_str() == "critical")
        .count();
    Ok(Some(PromptSummary {
        total,
        urgent,
        count: if urgent > 0 { urgent } else { total },
    }))
}

/// The cached summary for the repository holding `path`, or undefined when the cache is missing or stale.
pub fn read_prompt_summary(options: &PromptOptions) -> PortResult<Option<PromptSummary>> {
    let directory = match &options.cache_directory {
        Some(directory) => directory.clone(),
        None => {
            let env = process_env_json();
            default_scan_cache_directory(Some(&env))
                .map_err(|error| PortError::plain(error.message))?
        }
    };
    let now = options.now.unwrap_or_else(|| Utc::now().timestamp_millis());
    let start = js_resolve(&[&options.path]);
    let Some(git) = git_root(&start) else {
        return Ok(None);
    };
    let mut roots = vec![start.clone()];
    if git != start {
        roots.push(git);
    }
    for root in roots {
        if let Ok(Some(summary)) = summary_for_root(&root, &directory, now) {
            return Ok(Some(summary));
        }
    }
    Ok(None)
}

/// The text to print: empty without findings, a cache, or a fresh cache. JSON always prints a document.
pub fn render_prompt_segment(options: &PromptOptions) -> PortResult<String> {
    let summary = read_prompt_summary(options)?;
    if options.format == "json" {
        let mut document = Map::new();
        document.insert(
            "schemaVersion".to_owned(),
            Value::String("offing.prompt.v1".to_owned()),
        );
        document.insert("cached".to_owned(), Value::Bool(summary.is_some()));
        if let Some(summary) = summary {
            document.insert("total".to_owned(), Value::from(summary.total));
            document.insert("urgent".to_owned(), Value::from(summary.urgent));
            document.insert("count".to_owned(), Value::from(summary.count));
        }
        let rendered = serde_json::to_string(&Value::Object(document))
            .map_err(|error| PortError::plain(error.to_string()))?;
        return Ok(format!("{rendered}\n"));
    }
    Ok(match summary {
        Some(summary) if summary.count > 0 => format!("{}{}", options.symbol, summary.count),
        _ => String::new(),
    })
}

/// Runs `offing prompt` for already parsed arguments and returns the exit code (always 0).
pub fn run_prompt(parsed: &PromptArguments) -> PortResult<i64> {
    use std::io::Write;
    let options = PromptOptions::new(&parsed.path, &parsed.format, &parsed.symbol);
    let rendered = render_prompt_segment(&options)?;
    std::io::stdout()
        .write_all(rendered.as_bytes())
        .map_err(|error| PortError::plain(error.to_string()))?;
    Ok(0)
}
